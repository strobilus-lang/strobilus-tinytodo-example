// Policy 0.A: Any User can create a list they own
@id("0A")
permit (
    principal,
    action == Action::"CreateList",
    resource == Application::"TinyTodo"
);

// Policy 0.B: Any User can see what lists they own
permit (
    principal,
    action == Action::"GetLists",
    resource == Application::"TinyTodo"
);

// Policy 1: A User can perform any action on a List they own
permit (
  principal,
  action,
  resource is List
)
when { resource.owner == principal };

// // Policy 2: A User can see a List if they are either a reader or editor
// permit (
//     principal,
//     action == Action::"GetList",
//     resource
// )
// when { principal in resource.readers || principal in resource.editors };
// 
// // Policy 3: A User can update a List and its tasks if they are an editor
// permit (
//     principal,
//     action in
//         [Action::"UpdateList",
//          Action::"CreateTask",
//          Action::"UpdateTask",
//          Action::"DeleteTask"],
//     resource
// )
// when { principal in resource.editors };
