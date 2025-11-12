set shell := ["bash", "-euo", "pipefail", "-c"]

add-example:
    @bash scripts/add_example.sh
