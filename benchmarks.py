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

EXPERIMENT = 10   # number of processes
ITERATION = 10    # number of operations per process

# Deletes old result folder and makes a new one
def setup(folder_name: str):
    shutil.rmtree(folder_name, ignore_errors=True)
    os.makedirs(folder_name, exist_ok=True)
    print(f"> Setup \"{folder_name}\" completed")

# Compiles all crates in the "crates" folder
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
        # Starting server (Cedar or Strobilus)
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

        # Stopping server
        cleanup(process)

    print("\n> Done")


import threading
import _testimportmultiple

def send_concurrent_requests():
    results = {}

    binary = "./target/release/tinytodo-strobilus"

    def rq1(): 
        results["deletion"] = delete_list(list_id)

    def rq2(): 
        results["retrieval"] = retrieve_list(list_id)

    for i in range(ITERATION):

        process = subprocess.Popen([binary])

        list_id = create_list()

        # Check where to insert the delay in the strobilus server
        t1 = threading.Thread(target=rq1)
        t2 = threading.Thread(target=rq2)

        start = time.perf_counter()
        t1.start(); t2.start()
        t1.join(); t2.join()
        elapsed = time.perf_counter()-start

        print(f"\n> Elapsed: {elapsed:.3f}s")

        print(f"\n> Result iteration {i+1}")
        print(results)

        cleanup(process)

    print("\n> Done")



if __name__ == "__main__":
    # setup("results")
    build()
    send_concurrent_requests()
    # functionality_test("./target/release/tinytodo-strobilus")
    # run_sequential_benchmark("./target/release/tinytodo-cedar", "Cedar")
    # run_sequential_benchmark("./target/release/tinytodo-strobilus", "Strobilus")