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

import pandas as pd
import matplotlib.pyplot as plt
import os
from scipy.stats import mannwhitneyu
from benchmarks import EXPERIMENT, ITERATION

# Set global font sizes
plt.rc('axes', titlesize=22)     # Axes title
plt.rc('axes', labelsize=18)     # Axes labels
plt.rc('xtick', labelsize=18)    # X-axis tick labels
plt.rc('ytick', labelsize=18)    # Y-axis tick labels
plt.rc('legend', fontsize=18)    # Legend font size
plt.rc('font', size=14)          # Default font size

## --------------------------------------------------------------- ##

def prepare_data(results_path, name):

    print(f"> Prepare \"{name}\" data")

    # Load the CSV data
    tinytodo_cedar_cpu_time_path = f"./results/tinytodo-cedar/{results_path}"
    tinytodo_strobilus_cpu_time_path = f"./results/tinytodo-strobilus/{results_path}"

    # Parse CSV data
    strobilus_cpu_data = pd.read_csv(tinytodo_strobilus_cpu_time_path, header=None, names=["cpu_time"])
    cedar_cpu_data = pd.read_csv(tinytodo_cedar_cpu_time_path, header=None, names=["cpu_time"])

    # Create the DataFrame of times
    values = cedar_cpu_data["cpu_time"].to_numpy() / EXPERIMENT
    chunk_size = ITERATION
    n_chunks = len(values) // chunk_size 
    values = values[:n_chunks * chunk_size]
    reshaped = values.reshape((n_chunks, chunk_size)).T


    cedar_cpu_data = pd.DataFrame(reshaped)
    cedar_cpu_data.columns = range(cedar_cpu_data.shape[1])

    values = strobilus_cpu_data["cpu_time"].to_numpy() / EXPERIMENT
    chunk_size = ITERATION
    n_chunks = len(values) // chunk_size 
    values = values[:n_chunks * chunk_size]
    reshaped = values.reshape((n_chunks, chunk_size)).T

    strobilus_cpu_data = pd.DataFrame(reshaped)
    strobilus_cpu_data.columns = range(strobilus_cpu_data.shape[1])

    cpu_data = pd.DataFrame(columns=["mean_cedar", "std_cedar", "mean_strobilus", "std_strobilus"])

    cpu_data["mean_cedar"] = cedar_cpu_data.mean(axis=1)
    cpu_data["std_cedar"] = cedar_cpu_data.std(axis=1)
    cpu_data["mean_strobilus"] = strobilus_cpu_data.mean(axis=1)
    cpu_data["std_strobilus"] = strobilus_cpu_data.std(axis=1)

    return cpu_data

def calculate_pvalue(df, m1, m2):
    result = mannwhitneyu(df[m1], df[m2])
    print(">> U statistic:", result.statistic)
    print(">> P-value:", result.pvalue)

def calculate_performance(df, m1, m2):
    # Calculate percentage improvement per row
    series = (df[m1] - df[m2]) / df[m1] * 100

    # Compute summary statistics
    avg_improvement = series.mean()
    best_improvement = series.max()
    worst_improvement = series.min()

    print(">> Average improvement:", avg_improvement)
    print(">> Best improvement:", best_improvement)
    print(">> Worst improvement:", worst_improvement)

def generate_graph(df, name, title, lines=False):

    print(f"> Generate \"{name}\" plot")

    # Create a 'graphs' directory if it doesn't exist
    output_dir = "./graphs/"
    os.makedirs(output_dir, exist_ok=True)

    # Generate a box plot
    rows = list(range(1, len(df) + 1))

    plt.figure(figsize=(12, 7))
    plt.plot(rows, df["mean_cedar"], "x", label="Cedar")
    plt.plot(rows, df["mean_strobilus"], "o", label="Strobilus", markersize=2)
    plt.fill_between(rows, df["mean_cedar"] - df["std_cedar"], df["mean_cedar"] + df["std_cedar"], alpha=0.2)
    plt.fill_between(rows, df["mean_strobilus"] - df["std_strobilus"], df["mean_strobilus"] + df["std_strobilus"], alpha=0.2)

    plt.title(title)
    plt.xlabel("Number of request")  
    plt.ylabel("Elapsed time (ms)")
    plt.legend(["Cedar", "Strobilus"])
    plt.grid(True, which="both", linestyle='--', linewidth=0.5)

    # Handler for composed graphs
    if lines:
        xs = [100, 200, 300]
        for x in xs:
            plt.axvline(x, linestyle='--', color='gray')
        # add floating titles
        plt.text(50, 0, "Create List", ha="center", va="center")
        plt.text(150, 0, "Get List", ha="center", va="center")
        plt.text(250, 0, "Update List", ha="center", va="center")
        plt.text(350, 0, "Delete List", ha="center", va="center")

    plt.savefig(os.path.join(output_dir, f"{name}.png"))
    plt.close()

    # Print metrics
    calculate_pvalue(df, "mean_cedar", "mean_strobilus")
    calculate_performance(df, "mean_cedar", "mean_strobilus")

    print("> Done")

if __name__ == "__main__":
    g1 = prepare_data("create_list.csv", "create_list")
    g2 = prepare_data("get_list.csv", "get_list")
    g3 = prepare_data("update_list.csv", "update_list")
    g4 = prepare_data("delete_list.csv", "delete_list")

    generate_graph(g1, "create_list", "Comparison of Tinytodo \"create_list\" endpoint in Cedar and Strobilus")
    generate_graph(g2, "get_list", "Comparison of Tinytodo \"get_list\" endpoint in Cedar and Strobilus")
    generate_graph(g3, "update_list", "Comparison of Tinytodo \"update_list\" endpoint in Cedar and Strobilus")
    generate_graph(g4, "delete_list", "Comparison of Tinytodo \"delete_list\" endpoint in Cedar and Strobilus")

    g_tot = pd.concat([g1, g2, g3, g4])
    generate_graph(g_tot, "crud", "Comparison of Tinytodo CRUD scenario in Cedar and Strobilus", True)
