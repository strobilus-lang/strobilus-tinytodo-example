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

EXPERIMENT = 100   # number of processes
ITERATION = 1000    # number of operations per process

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

    for i in range(EXPERIMENT):
        process = subprocess.Popen([binary])
        time.sleep(0.5)
        print(f"\r> Progress: {i + 1}/{EXPERIMENT}", end="")

        # CREATE
        list_ids = [create_list() for _ in range(ITERATION)]

        # RETRIEVE
        [retrieve_list(lid) for lid in list_ids]

        # UPDATE
        [update_list(lid) for lid in list_ids]

        # DELETE
        [delete_list(lid) for lid in list_ids]

        cleanup(process)

    print("\n> Done")

if __name__ == "__main__":
    setup("results")
    build()
    run_sequential_benchmark("./target/release/tinytodo-cedar", "Cedar")
    run_sequential_benchmark("./target/release/tinytodo-strobilus", "Strobilus")
