#!/usr/bin/env bash
# Human-in-the-loop wev capture; never changes layouts or service configuration.
set -euo pipefail
command -v wev >/dev/null
command -v stdbuf >/dev/null
capture_dir=${1:-$(mktemp -d "${TMPDIR:-/tmp}/lan-mouse-altgr.XXXXXX")}
mkdir -p "$capture_dir"
observations="$capture_dir/observations.txt"
event_log="$capture_dir/wev.log"
printf 'Started: %s\n' "$(date -Is)" > "$observations"
printf 'Mode: Bluetooth keyboard on Mac, Lan Mouse sends to PC\n' >> "$observations"
stdbuf -oL -eL wev -f wl_keyboard > "$event_log" 2>&1 &
viewer_pid=$!
trap 'kill "$viewer_pid" 2>/dev/null || true' EXIT

step() {
    printf '\n>>> %s\n' "$1"
    read -r -p '    [Enter when done] ' _
}

capture() {
    local var="$1" question="$2" answer
    printf '\n>>> %s\n' "$question"
    read -r -p '    > ' answer
    printf -v "$var" '%s' "$answer"
}

printf 'Логи: %s\n' "$capture_dir"
printf 'wev записывает только события своего окна. Не вводите туда личный текст.\n'
printf 'Окно wev не является редактором; символы видны в логе событий.\n'
printf 'STATE=WAITING_FOR_HUMAN\n' >> "$observations"
step 'Клавиатура остаётся на Mac. Через Lan Mouse перейдите на PC. В окне wev нажмите по очереди: 3; правый Alt отдельно (нажать/отпустить); левый Alt+3; правый Alt+3. Отпускайте все клавиши между пробами. Вернитесь мышью в этот терминал и нажмите Enter.'
printf 'First group completed: %s\n' "$(date -Is)" >> "$observations"
step 'Снова сфокусируйте wev, нажмите Ctrl+Space один раз и повторите: 3; правый Alt отдельно; левый Alt+3; правый Alt+3. Вернитесь в этот терминал и нажмите Enter.'
printf 'Second group completed: %s\n' "$(date -Is)" >> "$observations"
capture NOTES 'Были ли отклонения от последовательности? Напишите none или краткое замечание.'
printf 'NOTES=%s\nSTATE=DONE\nFinished: %s\n' "$NOTES" "$(date -Is)" >> "$observations"
printf '\nГотово. События сохранены в %s. Сообщите Codex PC в Buzz, что тест завершён.\n' "$capture_dir"
