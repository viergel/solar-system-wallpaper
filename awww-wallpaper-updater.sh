#!/bin/bash

set -e

trap 'echo "Terminating wallpaper-updater..."; exit 0' TERM HUP INT

MONITORS=$(xrandr --query | grep connected | awk '{print $1}')

while true; do
  cargo run --release

  for monitor in $MONITORS; do
    awww img "solar_system.png" -o "$monitor" --transition-type simple --transition-fps 10 --transition-step 6
  done

  sleep 5
done
