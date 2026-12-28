#!/bin/bash
# prompt.sh <cadaster>: what a model gets for the cold test of the card: the card, the tasks, nothing else
cat <<P
Here is the complete description of a small scripting language for a CAD program. You know nothing else about the program.

$($1 --commands card)

Write one complete, separate script (.cdc) for each of these 12 tasks. Every script begins with an empty project. Answer with the 12 scripts only, each behind a line '### <number>' in a \`\`\`lua block.

$(cat "$(dirname "$0")/tasks.txt")
P
