#!/usr/bin/env bash
# Dictate (or transcribe an audio file) into .dictation/<name>.txt with whisper.cpp, fully offline.
# Usage: scripts/dictate.sh <name> [audio-file]
set -euo pipefail

name="${1:?usage: scripts/dictate.sh <name> [audio-file]}"
input="${2:-}"
model="${WHISPER_MODEL:-${XDG_CACHE_HOME:-$HOME/.cache}/whisper/ggml-large-v3-turbo-q5_0.bin}"
out_dir=".dictation"
wav="$out_dir/$name.wav"

[[ -f "$model" ]] || { echo "Model not found: $model (run: task dictate:setup)" >&2; exit 1; }
mkdir -p "$out_dir"
if [[ -e "$out_dir/$name.txt" ]]; then
  echo "$out_dir/$name.txt already exists, pick another name." >&2
  exit 1
fi

if [[ -n "$input" ]]; then
  ffmpeg -loglevel error -y -i "$input" -ar 16000 -ac 1 "$wav"
else
  pw-record --rate 16000 --channels 1 --format s16 "$wav" &
  rec_pid=$!
  read -r -p "Recording... press Enter to stop. " _
  kill -INT "$rec_pid"
  wait "$rec_pid" || true
fi

# Proper nouns from the spell-check dictionary steer whisper toward the right spelling.
vocabulary="$(jq -r '.ltex.dictionary.fr | unique | join(", ")' .ltex.json)"
whisper-cli --model "$model" --language fr --threads "$(nproc)" --no-prints \
  --prompt "Article de blog technique. $vocabulary." \
  --output-txt --output-file "$out_dir/$name" "$wav" >/dev/null

echo "Transcript: $out_dir/$name.txt (audio kept in $wav)"
echo "Next: ask Claude « transforme $out_dir/$name.txt en article »"
