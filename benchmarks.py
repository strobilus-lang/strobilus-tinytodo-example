#  Copyright 2026 Cybersecurity Lab, University of Udine or its affiliates. All Rights Reserved.
#
#  Licensed under the Apache License, Version 2.0 (the "License");
#  you may not use this file except in compliance with the License.
#  You may obtain a copy of the License at
#
#       https://www.apache.org/licenses/LICENSE-2.0
#
#  Unless required by applicable law or agreed to in writing, software
#  distributed under the License is distributed on an "AS IS" BASIS,
#  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#  See the License for the specific language governing permissions and
#  limitations under the License.

import subprocess
import requests
import os
import time
import shutil

# Config
CREATE_LIST_URL = "http://localhost:8080/api/list/create"
GET_LIST_URL_TEMPLATE = "http://localhost:8080/api/list/get?uid=User::\"andrew\"&list={}"
UPDATE_LIST_URL = "http://localhost:8080/api/list/update"
DELETE_LIST_URL = "http://localhost:8080/api/list/delete"

EXPERIMENT = 1000   # number of processes
ITERATION = 100    # number of operations per process

def setup(folder_name: str):
    shutil.rmtree(folder_name, ignore_errors=True)
    os.makedirs(folder_name, exist_ok=True)
    print(f"> Setup \"{folder_name}\" completed")

def build():
    subprocess.run(["cargo", "build", "--release"], check=True)

def cleanup(process: subprocess.Popen):
    print(f"\n>> Killing PID {process.pid}")
    process.terminate()
    time.sleep(0.5)
    if process.poll() is None:
        print(f"\n>> Force killing PID {process.pid}")
        process.kill()

def create_list():
    return requests.post(CREATE_LIST_URL, json={"uid": "User::\"andrew\"", "name": "Test0"}).json()

def retrieve_list(list_id):
    url = GET_LIST_URL_TEMPLATE.format(list_id)
    return requests.get(url).json()

def update_list(list_id):
    return requests.post(UPDATE_LIST_URL, json={"uid": "User::\"andrew\"", "list": list_id, "name": "Test1"}).json()

def delete_list(list_id):
    return requests.delete(DELETE_LIST_URL, json={"uid": "User::\"andrew\"", "list": list_id}).json()

def run_sequential_benchmark(binary: str, name: str):
    print(f"> Starting Tinytodo {name} benchmark")

    for exp in range(EXPERIMENT):
        process = subprocess.Popen([binary])
        time.sleep(0.5)
        print(f"\n> Experiment: {exp + 1}/{EXPERIMENT}")

        list_ids = []

        # CREATE
        for it in range(ITERATION):
            lid = create_list()
            list_ids.append(lid)
            print(f"\r>> Iteration Create: {it + 1}/{ITERATION}", end="")
        print()

        # RETRIEVE
        for it, lid in enumerate(list_ids):
            retrieve_list(lid)
            print(f"\r>> Iteration Retrieve: {it + 1}/{len(list_ids)}", end="")
        print()

        # UPDATE
        for it, lid in enumerate(list_ids):
            update_list(lid)
            print(f"\r>> Iteration Update: {it + 1}/{len(list_ids)}", end="")
        print()

        # DELETE
        for it, lid in enumerate(list_ids):
            delete_list(lid)
            print(f"\r>> Iteration Delete: {it + 1}/{len(list_ids)}", end="")
        print()

        cleanup(process)

    print("\n> Done")

if __name__ == "__main__":
    setup("results")
    build()
    run_sequential_benchmark("./target/release/tinytodo-cedar", "Cedar")
    run_sequential_benchmark("./target/release/tinytodo-strobilus", "Strobilus")
