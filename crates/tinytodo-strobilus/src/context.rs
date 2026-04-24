/*
 * Copyright 2022-2023 Amazon.com, Inc. or its affiliates. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      https://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use cpu_time::{ProcessTime, ThreadTime};
use itertools::{Itertools, MultiPeek};
use lazy_static::lazy_static;
use std::cell::UnsafeCell;
use std::{collections::HashMap, sync::Arc};
use std::path::PathBuf;
use tracing::{error, info, trace};

use strobilus::{
    CedarSchemaError, Context, Decision, Diagnostics, Entities, ParseErrors, PolicySet, PolicySetError, Request, RestrictedExpression, Schema, SchemaError, StrobilusAuthorizer, ValidationMode, Validator, authorization_errors, read_obligations
};

use thiserror::Error;
use tokio::sync::{
    mpsc::{Receiver, Sender},
    oneshot,
};

use crate::{
    api::{
        AddShare, CreateList, CreateTask, DeleteList, DeleteShare, DeleteTask, Empty, GetList,
        GetLists, UpdateList, UpdateTask,
    },
    context,
    entitystore::{EntityDecodeError, EntityStore},
    objects::List,
    policy_store,
    util::{EntityUid, ListUid, TYPE_LIST, UserUid, save_measure_time},
};

#[cfg(feature = "use-templates")]
use crate::{api::ShareRole, util::UserOrTeamUid};
#[cfg(feature = "use-templates")]
use cedar_policy::{PolicyId, SlotId};

// There's almost certainly a nicer way to do this than having separate `sender` fields

#[derive(Debug)]
pub enum AppResponse {
    GetList(Box<List>),
    Euid(EntityUid),
    Lists(Vec<List>),
    TaskId(i64),
    Unit(()),
}

impl AppResponse {
    pub fn euid(v: impl Into<EntityUid>) -> Self {
        Self::Euid(v.into())
    }
}

impl TryInto<i64> for AppResponse {
    type Error = Error;

    fn try_into(self) -> std::result::Result<i64, Self::Error> {
        match self {
            AppResponse::TaskId(id) => Ok(id),
            _ => Err(Error::Type),
        }
    }
}

impl TryInto<List> for AppResponse {
    type Error = Error;

    fn try_into(self) -> std::result::Result<List, Self::Error> {
        match self {
            AppResponse::GetList(l) => Ok(*l),
            _ => Err(Error::Type),
        }
    }
}

impl TryInto<EntityUid> for AppResponse {
    type Error = Error;
    fn try_into(self) -> std::result::Result<EntityUid, Self::Error> {
        match self {
            AppResponse::Euid(e) => Ok(e),
            _ => Err(Error::Type),
        }
    }
}

impl TryInto<Empty> for AppResponse {
    type Error = Error;

    fn try_into(self) -> std::result::Result<Empty, Self::Error> {
        match self {
            AppResponse::Unit(()) => Ok(Empty::default()),
            _ => Err(Error::Type),
        }
    }
}

impl TryInto<Vec<List>> for AppResponse {
    type Error = Error;
    fn try_into(self) -> std::result::Result<Vec<List>, Self::Error> {
        match self {
            AppResponse::Lists(l) => Ok(l),
            _ => Err(Error::Type),
        }
    }
}

#[derive(Debug)]
pub enum AppQueryKind {
    // List CRUD
    CreateList(CreateList),
    GetList(GetList),
    UpdateList(UpdateList),
    DeleteList(DeleteList),

    // Task CRUD
    CreateTask(CreateTask),
    UpdateTask(UpdateTask),
    DeleteTask(DeleteTask),

    // Lists
    GetLists(GetLists),

    // Shares
    AddShare(AddShare),
    DeleteShare(DeleteShare),

    // Policy Set Updates
    UpdatePolicySet(PolicySet),
}

#[derive(Debug)]
pub struct AppQuery {
    kind: AppQueryKind,
    sender: oneshot::Sender<Result<AppResponse>>,
}

impl AppQuery {
    pub fn new(kind: AppQueryKind, sender: oneshot::Sender<Result<AppResponse>>) -> Self {
        Self { kind, sender }
    }
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum ContextError {
    #[error("{0}")]
    IO(#[from] std::io::Error),
    #[error("Error Parsing Json Schema: {0}")]
    JsonSchema(#[from] SchemaError),
    #[error("Error Parsing Human-readable Schema: {0}")]
    CedarSchema(#[from] CedarSchemaError),
    #[error("Error Parsing PolicySet: {0}")]
    Policy(#[from] ParseErrors),
    #[error("Error Processing PolicySet: {0}")]
    PolicySet(#[from] PolicySetError),
    #[error("Validation Failed: {0}")]
    Validation(String),
    #[error("Error Deserializing Json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("General error: {0}")]
    GeneralError(String),
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("No Such Entity: {0}")]
    NoSuchEntity(EntityUid),
    #[error("Entity Decode Error: {0}")]
    EntityDecode(#[from] EntityDecodeError),
    #[error("Authorization Denied")]
    AuthDenied(Diagnostics),
    #[error("The list {0} does not contain a task with id {1}")]
    InvalidTaskId(EntityUid, i64),
    #[error("Internal Error")]
    TokioSend(#[from] tokio::sync::mpsc::error::SendError<AppQuery>),
    #[error("Internal Error")]
    TokioRecv(#[from] tokio::sync::oneshot::error::RecvError),
    #[error("Internal Error")]
    Type,
    #[error("Internal Error")]
    IO(#[from] std::io::Error),
    #[error("Error Parsing PolicySet: {0}")]
    Policy(#[from] ParseErrors),
    #[error("Error updating PolicySet: {0}")]
    PolicySet(#[from] PolicySetError),
    #[error("Error constructing authorization request: {0}")]
    Request(String),
    #[error("General error: {0}")]
    GeneralError(String),
}

impl Error {
    pub fn no_such_entity(euid: impl Into<EntityUid>) -> Self {
        Self::NoSuchEntity(euid.into())
    }
}

lazy_static! {
    pub static ref APPLICATION_TINY_TODO: EntityUid = r#"Application::"TinyTodo""#.parse().unwrap();
    static ref ACTION_EDIT_SHARE: EntityUid = r#"Action::"EditShare""#.parse().unwrap();
    static ref ACTION_UPDATE_TASK: EntityUid = r#"Action::"UpdateTask""#.parse().unwrap();
    static ref ACTION_CREATE_TASK: EntityUid = r#"Action::"CreateTask""#.parse().unwrap();
    static ref ACTION_DELETE_TASK: EntityUid = r#"Action::"DeleteTask""#.parse().unwrap();
    static ref ACTION_GET_LISTS: EntityUid = r#"Action::"GetLists""#.parse().unwrap();
    static ref ACTION_GET_LIST: EntityUid = r#"Action::"GetList""#.parse().unwrap();
    static ref ACTION_CREATE_LIST: EntityUid = r#"Action::"CreateList""#.parse().unwrap();
    static ref ACTION_UPDATE_LIST: EntityUid = r#"Action::"UpdateList""#.parse().unwrap();
    static ref ACTION_DELETE_LIST: EntityUid = r#"Action::"DeleteList""#.parse().unwrap();
}

pub struct MyAuthorizer {
    authorizer: UnsafeCell<StrobilusAuthorizer>,
}

unsafe impl Sync for MyAuthorizer {}

pub struct AppContext {
    entities: EntityStore,
    authorizer: Arc<MyAuthorizer>,
    policies: PolicySet,
    schema: Schema,
    recv: Receiver<AppQuery>,
}

impl std::fmt::Debug for AppContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<AppContext>")
    }
}

#[derive(Debug, Error)]
enum ReadError {
    #[error("{0}")]
    Parse(#[from] ParseErrors),
    #[error("{0}")]
    Semantics(#[from] PolicySetError),
}

impl From<ReadError> for ContextError {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::Parse(e) => ContextError::Policy(e),
            ReadError::Semantics(e) => ContextError::PolicySet(e),
        }
    }
}

impl From<ReadError> for Error {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::Parse(e) => Error::Policy(e),
            ReadError::Semantics(e) => Error::PolicySet(e),
        }
    }
}
/// Renames policies and templates based on (@id("new_id") annotation.
/// If no such annotation exists, it keeps the current id.
///
/// This will rename template-linked policies to the id of their template, which may
/// cause id conflicts, so only call this function before linking
/// templates into the policy set.
fn rename_from_id_annotation(ps: PolicySet) -> std::result::Result<PolicySet, ReadError> {
    let mut new_ps = PolicySet::new();
    let t_iter = ps.templates().map(|t| match t.annotation("id") {
        None => Ok(t.clone()),
        Some(anno) => {
            //info!("Found template with ID {}!",anno);
            anno.parse().map(|a| t.new_id(a))
        }
    });
    for t in t_iter {
        let template = t.unwrap_or_else(|never| match never {});
        new_ps.add_template(template)?;
    }
    let p_iter = ps.policies().map(|p| match p.annotation("id") {
        None => Ok(p.clone()),
        Some(anno) => {
            //info!("Found policy with ID {}!",anno);
            anno.parse().map(|a| p.new_id(a))
        }
    });
    for p in p_iter {
        let policy = p.unwrap_or_else(|never| match never {});
        new_ps.add(policy)?;
    }
    Ok(new_ps)
}

impl AppContext {
    #[tracing::instrument(skip_all)]
    pub fn spawn(
        entities_path: impl Into<PathBuf>,
        schema_path: impl Into<PathBuf>,
        policies_path: impl Into<PathBuf>,
        obligations_path: &str,
    ) -> std::result::Result<Sender<AppQuery>, ContextError> {
        let schema_path = schema_path.into();
        let policies_path = policies_path.into();
        let schema_file = std::fs::File::open(&schema_path)?;
        let (schema, _) = Schema::from_cedarschema_file(schema_file)?;

        let entities_file = std::fs::File::open(entities_path.into())?;
        let entities: EntityStore = serde_json::from_reader(entities_file)?;

        let policy_src = std::fs::read_to_string(&policies_path)?;
        let policies0 = policy_src.parse()?;
        let policies = rename_from_id_annotation(policies0)?;
        let obligations = read_obligations(obligations_path)
            .map_err(|_| ContextError::GeneralError("Can't parse obligations...".to_string()))?;
        let validator = Validator::new(schema.clone());
        let output = validator.validate(&policies, ValidationMode::default());
        if output.validation_passed() {
            info!("Validation passed!");
            
            let authorizer = UnsafeCell::new(StrobilusAuthorizer::new(
                policies.clone(),
                obligations,
                entities.as_entities(&schema),
            ));

            let authorizer = Arc::new(MyAuthorizer { authorizer });

            let (send, recv) = tokio::sync::mpsc::channel(100);
            // let tx = send.clone();
            
            tokio::spawn(async move {
                info!("Serving application server!");
                // policy_store::spawn_watcher(policies_path, tx).await;
                let c = Self {
                    entities,
                    authorizer,    
                    policies,
                    schema,
                    recv,
                }; 
                c.serve().await
            });

            Ok(send)
        } else {
            let error_string = output
                .validation_errors()
                .map(|err| format!("{err}"))
                .join("\n");
            Err(ContextError::Validation(error_string))
        }
    }

    #[tracing::instrument]
    async fn serve(mut self) -> Result<()> {
        // User A creates list 1, shared with user B
        // Share remove transaction is started
        // Before change is applied, User B start to update the list
        // Result: list 1 is updated by User B, even though share remove transaction arrived before update started
        // In a serialized setting this should't have happened

        // I need:
        // AppQueryKind::CreateList 
        // AppQueryKind::AddShare
        // AppQueryKind::DeleteShare
        // AppQueryKind::CreateTask
        // AppQueryKind::GetList

        loop {
            if let Some(msg) = self.recv.recv().await {
                // Added to test serialization
                // tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                let authorizer = Arc::clone(&self.authorizer);
                let r = match msg.kind {
                    AppQueryKind::GetList(r) => {
                        tokio::spawn(async {
                            Self::get_list(authorizer, r)
                        })
                    },
                    AppQueryKind::CreateList(r) => {
                        let euid = self
                            .entities
                            .fresh_euid::<ListUid>(TYPE_LIST.clone())
                            .unwrap();
                        tokio::spawn(async {
                            Self::create_list(authorizer, r, euid)
                        })
                    },
                    // AppQueryKind::UpdateList(r) => self.update_list(r),
                    // AppQueryKind::DeleteList(r) => self.delete_list(r),
                    //AppQueryKind::CreateTask(r) => self.create_task(r),
                    //AppQueryKind::UpdateTask(r) => self.update_task(r),
                    //AppQueryKind::DeleteTask(r) => self.delete_task(r),
                    //AppQueryKind::GetLists(r) => self.get_lists(r),
                    //AppQueryKind::AddShare(r) => self.add_share(r),
                    //AppQueryKind::DeleteShare(r) => self.delete_share(r),
                    //AppQueryKind::UpdatePolicySet(set) => self.update_policy_set(set),
                    _ => {
                        tokio::spawn(async {
                            Err(Error::GeneralError("Not implemented".to_string()))
                        })
                    },
                };
                // if let Err(e) = msg.sender.send(r) {
                //     trace!("Failed send response: {:?}", e);
                // }
            }
        }
    }

    #[tracing::instrument(skip(policy_set))]
    fn update_policy_set(&mut self, policy_set: PolicySet) -> Result<AppResponse> {
        let mut new_policies = rename_from_id_annotation(policy_set)?;
        let mut err = false;
        // for each existing template-linked policy,
        //   link against the new version of the template in the new policy set if present
        for p in self.policies.policies() {
            match p.template_id() {
                None => (), // not a template-linked policy
                Some(tid) => {
                    // template-linked policy
                    match new_policies.template(tid) {
                        None => {
                            // template not in new policy set
                            let pid = p.id();
                            err = true;
                            error!(
                                "Error when reloading policies: Could not find policy template {tid} to link {pid}"
                            )
                        }
                        Some(_) => {
                            // found template in new policy set; link into new policy set
                            let vals = p.template_links().expect(
                                "Error when reloading policies: Template with no matching links",
                            );
                            new_policies.link(tid.clone(), p.id().clone(), vals)?
                        }
                    }
                }
            }
        }
        // no error during relinking; now validate policies
        if !err {
            let validator = Validator::new(self.schema.clone());
            let output = validator.validate(&new_policies, ValidationMode::default());
            if !output.validation_passed() {
                for e in output.validation_errors() {
                    error!("Error validating linked policies: {e}")
                }
            } else {
                self.policies = new_policies;
                info!("Reloaded policy set")
            }
        }
        Ok(AppResponse::Unit(()))
    }

    // Computes the name of the template-linked policy; only relevant with "use-templates" feature enabled
    // This function is injective, ensuring that different share permissions will have different policy IDs
    #[cfg(feature = "use-templates")]
    fn linked_policy_id(role: ShareRole, target: UserOrTeamUid, list: ListUid) -> PolicyId {
        let pid_prefix = match role {
            ShareRole::Reader => "reader",
            ShareRole::Editor => "editor",
        };
        let target_eid = target.as_ref().id().escaped();
        // Note: A List EID is controlled by TinyTodo, and will always be a number
        let list_eid = list.as_ref().id().escaped();
        PolicyId::new(&format!("{pid_prefix}[{target_eid}][{list_eid}]"))
    }

    /*
    fn add_share(&mut self, r: AddShare) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_EDIT_SHARE, &r.list, None)?;
        #[cfg(feature = "use-templates")]
        {
            // Confirm that the identified list and sharer are known
            let _list = self.entities.get_list(&r.list)?;
            let _target_entity = self.entities.get_user_or_team_mut(&r.share_with)?;
            // Link a template to register the new permission
            let tid = match r.role {
                ShareRole::Reader => PolicyId::new("reader-template"),
                ShareRole::Editor => PolicyId::new("editor-template"),
            };
            // Construct template linking environment
            let target_euid: &cedar_policy::EntityUid = r.share_with.as_ref();
            let list_euid: &cedar_policy::EntityUid = r.list.as_ref();
            let env: std::collections::HashMap<SlotId, cedar_policy::EntityUid> = [
                (SlotId::principal(), target_euid.clone()),
                (SlotId::resource(), list_euid.clone()),
            ]
            .into_iter()
            .collect();
            // Link it!
            let pid = Self::linked_policy_id(r.role, r.share_with, r.list);
            self.policies.link(tid, pid.clone(), env)?;
            info!("Created policy {pid}");
        }
        #[cfg(not(feature = "use-templates"))]
        {
            let list = self.entities.get_list(&r.list)?;
            let team_uid = list.get_team(r.role).clone();
            let target_entity = self.entities.get_user_or_team_mut(&r.share_with)?;
            target_entity.insert_parent(team_uid);
        }
        Ok(AppResponse::Unit(()))
    }

    fn delete_share(&mut self, r: DeleteShare) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_EDIT_SHARE, &r.list, None)?;
        #[cfg(feature = "use-templates")]
        {
            // Confirm that the identified list and un-sharer are known
            let _list = self.entities.get_list(&r.list)?;
            let _target_entity = self.entities.get_user_or_team_mut(&r.unshare_with)?;
            // Unlink the policy that provided the permission
            let pid = Self::linked_policy_id(r.role, r.unshare_with, r.list);
            self.policies.unlink(pid.clone())?;
            info!("Removed policy {pid}");
        }
        #[cfg(not(feature = "use-templates"))]
        {
            let list = self.entities.get_list(&r.list)?;
            let team_uid = list.get_team(r.role).clone();
            let target_entity = self.entities.get_user_or_team_mut(&r.unshare_with)?;
            target_entity.delete_parent(&team_uid);
        }
        Ok(AppResponse::Unit(()))
    }

    fn update_task(&mut self, r: UpdateTask) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_UPDATE_TASK, &r.list, None)?;
        let list = self.entities.get_list_mut(&r.list)?;
        let task = list
            .get_task_mut(r.task)
            .ok_or_else(|| Error::InvalidTaskId(r.list.into(), r.task))?;
        if let Some(state) = r.state {
            task.set_state(state);
        }
        if let Some(name) = r.name {
            task.set_name(name);
        }
        Ok(AppResponse::Unit(()))
    }

    fn create_task(&mut self, r: CreateTask) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_CREATE_TASK, &r.list, None)?;
        let list = self.entities.get_list_mut(&r.list)?;
        let task_id = list.create_task(r.name);
        Ok(AppResponse::TaskId(task_id))
    }

    fn delete_task(&mut self, r: DeleteTask) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_DELETE_TASK, &r.list, None)?;
        let list = self.entities.get_list_mut(&r.list)?;
        list.delete_task(r.task)
            .ok_or_else(|| Error::InvalidTaskId(r.list.into(), r.task))?;
        Ok(AppResponse::Unit(()))
    }
    */

    /*
    fn get_lists(&self, r: GetLists) -> Result<AppResponse> {
        self.is_authorized(&r.uid, &*ACTION_GET_LISTS, &*APPLICATION_TINY_TODO)?;
        let entities: Entities = self.entities.as_entities(&self.schema);
        let partial_request = RequestBuilder::default()
            .action(ACTION_GET_LIST.as_ref().clone().into())
            .principal(strobilus::EntityUid::from(EntityUid::from(
                r.uid.clone(),
            )))
            .build();
        let partial_response =
            self.authorizer
                .is_authorized_partial(&partial_request, &self.policies, &entities);

        let slice = self.entities.get_lists();

        Ok(AppResponse::Lists(
                slice
                .filter(|t| matches!(
                    partial_response.reauthorize_with_bindings(
                        std::iter::once(
                            ("resource".into(), &RestrictedExpression::new_entity_uid(EntityUid::from(t.uid().clone()).into()))),
                        &self.authorizer,
                        &entities),
                    Ok(r) if matches!(r.decision(), Some(Decision::Allow))))
                .cloned()
                .collect::<Vec<List>>(),
        ))
    }
    */

    fn create_list(authorizer: Arc<MyAuthorizer>, r: CreateList, euid:ListUid) -> Result<AppResponse> {
        let timer = ThreadTime::now();

        // let euid = self
        //     .entities
        //     .fresh_euid::<ListUid>(TYPE_LIST.clone())
        //     .unwrap();

        Self::is_authorized(
            authorizer,
            &r.uid,
            &*ACTION_CREATE_LIST,
            &*APPLICATION_TINY_TODO,
            Some(HashMap::from([
                (
                    "uid",
                    RestrictedExpression::new_entity_uid(EntityUid::from(euid.clone()).into()),
                ),
                (
                    "owner",
                    RestrictedExpression::new_entity_uid(EntityUid::from(r.uid.clone()).into()),
                ),
                ("tasks", RestrictedExpression::new_set(std::iter::empty())),
                ("name", RestrictedExpression::new_string(r.name.clone())),
            ])),
        )?;

        save_measure_time(
            timer.elapsed(),
            "./results/tinytodo-strobilus/create_list.csv",
        );
        //println!("#CREATE#{}", timer.elapsed().as_nanos());

        Ok(AppResponse::euid(euid))
    }

    fn get_list(authorizer: Arc<MyAuthorizer>, r: GetList) -> Result<AppResponse> {
        let timer = ThreadTime::now();

        Self::is_authorized(authorizer, &r.uid, &*ACTION_GET_LIST, &r.list, None)?;

        save_measure_time(timer.elapsed(), "./results/tinytodo-strobilus/get_list.csv");

        //let list = self.entities.get_list(&r.list)?.clone();
        // let binding = self.authorizer.clone().entities();
        // let _ = binding
        //     .get(&EntityUid::from(r.list))
        //     .expect("Can't find entity");
        //Ok(AppResponse::GetList(Box::new(list.clone().into())))
        Ok(AppResponse::Unit(()))
    }

    /* 
    fn update_list(&mut self, r: UpdateList) -> Result<AppResponse> {
        let timer = ThreadTime::now();

        self.is_authorized(
            &r.uid,
            &*ACTION_UPDATE_LIST,
            &r.list,
            Some(HashMap::from([
                (
                    "uid",
                    RestrictedExpression::new_entity_uid(EntityUid::from(r.list.clone()).into()),
                ),
                (
                    "owner",
                    RestrictedExpression::new_entity_uid(EntityUid::from(r.uid.clone()).into()),
                ),
                ("tasks", RestrictedExpression::new_set(std::iter::empty())),
                ("name", RestrictedExpression::new_string(r.name.clone())),
            ])),
        )?;

        save_measure_time(
            timer.elapsed(),
            "./results/tinytodo-strobilus/update_list.csv",
        );

        //let list = self.entities.get_list_mut(&r.list)?;
        //list.update_name(r.name);
        Ok(AppResponse::Unit(()))
    }
    */

    /*
    fn delete_list(&mut self, r: DeleteList) -> Result<AppResponse> {
        let timer = ThreadTime::now();

        self.is_authorized(&r.uid, &*ACTION_DELETE_LIST, &r.list, None)?;

        save_measure_time(
            timer.elapsed(),
            "./results/tinytodo-strobilus/delete_list.csv",
        );

        //self.entities.delete_entity(&r.list)?;
        Ok(AppResponse::Unit(()))
    }
     */

    #[tracing::instrument(skip_all)]
    pub fn is_authorized(
        authorizer: Arc<MyAuthorizer>,
        principal: impl AsRef<EntityUid>,
        action: impl AsRef<EntityUid>,
        resource: impl AsRef<EntityUid>,
        params: Option<HashMap<&str, RestrictedExpression>>,
    ) -> Result<()> {
        let context = Context::from_pairs(
            params
                .unwrap_or_default()
                .into_iter()
                .map(|(k, v)| (k.to_string(), v)),
        );

        //let es = self.entities.as_entities(&self.schema);
        let q = Request::new(
            principal.as_ref().clone().into(),
            action.as_ref().clone().into(),
            resource.as_ref().clone().into(),
            context.unwrap_or(Context::empty()),
            // try set none
            //Some(&self.schema),
            None,
        )
        .map_err(|e| Error::Request(e.to_string()))?;
        info!(
            "is_authorized request: principal: {}, action: {}, resource: {}",
            principal.as_ref(),
            action.as_ref(),
            resource.as_ref()
        );

        let response: Decision;
        let ptr = authorizer.authorizer.get();

        unsafe  {
            response = (&mut *ptr).is_authorized(q);
        }
        
        info!("Auth response: {:?}", response);
        match response {
            Decision::Allow => Ok(()),
            Decision::Deny => Err(Error::GeneralError(
                "You got Deny, how sad ... :(".to_string(),
            )),
        }
    }
}
