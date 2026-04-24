docker build -t tinytodo:pldi2026 . ; `
docker run -it `
    --name tinytodo `
    -w /tinytodo `
    -v "${PWD}\results:/results" `
    -v "${PWD}\graphs:/graphs" `
    tinytodo:pldi2026  