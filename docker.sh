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

#!/usr/bin/env sh
docker build -t tinytodo:sacmat2026 . && \
docker run -it --rm \
    --user $(id -u):$(id -g) \
    -w /tinytodo \
    -v ./results:/results \
    -v ./graphs:/graphs \
    tinytodo:sacmat2026
