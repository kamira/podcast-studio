#!/bin/bash
# install_llm_check_mac.sh — 在 Apple Silicon Mac 安裝內建引擎命令列工具 llm-check(CHG-20261206-01)
#
# 流程:參數 → 平台(Darwin + arm64)→ 前置檢查 → 安裝路徑與執行檔可否替換 → 離線建置 Metal 版
#       → 安裝執行檔(暫存名 + mv)→ llm-check list 讀清單 → 每個模型:略過 / 從 Ollama 快取 APFS clone /
#       印取得說明 → 包裝腳本 → 模型齊全時 llm-check verify。
#
# 安裝位置:
#   ~/.local/share/podcast-studio/llm/llm-check        實際執行檔
#   ~/.local/share/podcast-studio/llm/models/          模型目錄(執行檔旁的 models/)
#   ~/.local/share/podcast-studio/llm/.installed-by-podcast-studio   安裝標記檔
#   ~/.local/bin/llm-check                             sh 包裝腳本(exec 實際執行檔;不用符號連結,
#                                                      因為 current_exe 會回傳連結本身的路徑)
#
# 約束(CHG-20261206-01 Global Constraints):
#   - 零網路:不呼叫任何下載或版本控制工具;cargo 一律 --locked --offline,並設 CARGO_NET_OFFLINE、
#     RUSTUP_AUTO_INSTALL=0。前置條件缺少時只印說明,不代為安裝。
#   - 不刪檔:只刪除安裝目錄內本次自己建立、尚未完成的暫存檔;Ollama 快取只讀不寫;不用 sudo、
#     不建立符號連結、不寫 shell 設定檔。
#   - 模型清單只取自 llm-check list 的輸出,本腳本不另存常數。
#   - 相容 macOS 內建的 bash 3.2。
#
# 退出碼:0 = 執行檔與包裝就位且 verify 全部相符;1 = 前置條件、建置或安裝失敗;
#         2 = 參數錯誤或平台不支援;3 = 執行檔已就位,但模型未齊、verify 不符或包裝位置被占用。
#
# 讀取的環境變數:
#   OLLAMA_MODELS     Ollama 的模型根目錄(Ollama 本身的變數;預設 ~/.ollama/models)
#   CARGO_TARGET_DIR  cargo 的輸出目錄(cargo 本身的變數;預設 <repo>/target)
# 以下環境變數**只供測試使用**(tests/test_install_llm_check_mac.py),不屬使用者介面,正式安裝不要設定:
#   LLM_INSTALL_EXE   以指定的執行檔代替建置(測試不跑 cargo)
set -euo pipefail

# 解析 llm-check 輸出時以位元組比對,結果不隨使用者的語系設定改變
LC_ALL=C
export LC_ALL
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0

WRAP_MARK='# podcast-studio llm-check 包裝(CHG-20261206-01)'
MARKER_TEXT='podcast-studio llm-check 安裝目錄(CHG-20261206-01)'
MODEL_MEDIA_TYPE='application/vnd.ollama.image.model'
TAB=$'\t'

# 目前唯一一個尚未完成的暫存檔(一律在安裝目錄內);失敗或中斷時清除
CUR_TMP=""
cleanup() {
	if [ -n "$CUR_TMP" ] && [ -f "$CUR_TMP" ] && [ ! -L "$CUR_TMP" ]; then
		rm -f "$CUR_TMP"
	fi
	CUR_TMP=""
}

usage() {
	cat <<'USAGE'
用法:
  scripts/install_llm_check_mac.sh [--dry-run]
  scripts/install_llm_check_mac.sh --help
在 Apple Silicon Mac 離線建置 Metal 版 llm-check,安裝到 ~/.local/share/podcast-studio/llm/,
模型從 Ollama 快取以 APFS clone 放入(不下載),並在 ~/.local/bin/llm-check 放包裝腳本。
  --dry-run  只檢查、不建置、不寫入任何檔案
  --help     顯示本說明
可重複執行;用法見 PODCAST_STUDIO.md §7.1。
USAGE
}

err() { printf '%s\n' "$*" >&2; }
say() { printf '%s\n' "$*"; }

# 檔案位元組數(不跟隨連結)
file_size() { stat -f %z "$1"; }

# 一般檔(不是符號連結)
is_plain_file() { [ -f "$1" ] && [ ! -L "$1" ]; }

# 路徑存在(含懸空的符號連結)
path_exists() { [ -e "$1" ] || [ -L "$1" ]; }

# 讀 llm-check list 的輸出(stdin),每個模型印一行,欄位以 tab 分隔:
#   檔名 位元組數 SHA-256 來源repo 修訂版號 Ollama名稱
# 格式不符(缺欄、位元組數非數字、SHA-256 不是 64 個小寫十六進位、檔名含路徑字元)時回 1。
parse_list() {
	local line cur_file="" rest size sha tmp src repo rev name n=0
	while IFS= read -r line || [ -n "$line" ]; do
		case "$line" in
			"  清單:"*)
				[ -n "$cur_file" ] || return 1
				rest=${line#"  清單:"}
				case "$rest" in *" 位元組;SHA-256 "*";授權 "*";來源 "*";Ollama 名稱 "*) ;; *) return 1 ;; esac
				size=${rest%%" 位元組;"*}
				tmp=${rest#*";SHA-256 "}
				sha=${tmp%%";授權 "*}
				tmp=${rest#*";來源 "}
				src=${tmp%%";Ollama 名稱 "*}
				repo=${src%%@*}
				rev=${src#*@}
				name=${rest#*";Ollama 名稱 "}
				case "$size" in "" | *[!0-9]*) return 1 ;; esac
				case "$sha" in *[!0-9a-f]*) return 1 ;; esac
				[ ${#sha} -eq 64 ] || return 1
				[ -n "$repo" ] && [ -n "$name" ] && [ "$src" != "$repo" ] || return 1
				printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$cur_file" "$size" "$sha" "$repo" "$rev" "$name"
				n=$((n + 1))
				cur_file=""
				;;
			" "*) ;;
			*"):"*)
				cur_file=${line#*"):"}
				case "$cur_file" in "" | . | .. | *[!A-Za-z0-9._-]*) return 1 ;; esac
				;;
		esac
	done
	[ "$n" -gt 0 ]
}

# 讀 llm-check verify 的輸出(stdin),每個「不符:{角色}({顯示名}){檔名}——{原因}」行印出檔名
parse_verify_mismatch() {
	local line x
	while IFS= read -r line || [ -n "$line" ]; do
		case "$line" in
			"不符:"*")"*"——"*)
				x=${line#"不符:"}
				x=${x#*")"}
				printf '%s\n' "${x%%"——"*}"
				;;
		esac
	done
}

# Ollama 名稱「主機/命名空間/模型:標籤」→ manifest 的相對路徑「主機/命名空間/模型/標籤」;其他形式回 1
ollama_manifest_rel() {
	local name=$1 path tag host ns model part
	case "$name" in */*/*:*) ;; *) return 1 ;; esac
	path=${name%:*}
	tag=${name##*:}
	host=${path%%/*}
	ns=${path#*/}
	model=${ns#*/}
	ns=${ns%%/*}
	[ "$host/$ns/$model" = "$path" ] || return 1
	for part in "$host" "$ns" "$model" "$tag"; do
		case "$part" in "" | . | .. | *[!A-Za-z0-9._-]*) return 1 ;; esac
	done
	printf '%s\n' "$path/$tag"
}

# manifest 中第一個 model 層的「digest<tab>size」;沒有或讀不出時回 1
manifest_model_layer() {
	local manifest=$1 i=0 mt digest size
	while mt=$(plutil -extract "layers.$i.mediaType" raw -o - "$manifest" 2>/dev/null); do
		if [ "$mt" = "$MODEL_MEDIA_TYPE" ]; then
			digest=$(plutil -extract "layers.$i.digest" raw -o - "$manifest" 2>/dev/null) || return 1
			size=$(plutil -extract "layers.$i.size" raw -o - "$manifest" 2>/dev/null) || return 1
			printf '%s\t%s\n' "$digest" "$size"
			return 0
		fi
		i=$((i + 1))
	done
	return 1
}

download_hint() {
	# $1 檔名 $2 位元組數 $3 來源 repo $4 修訂版號 $5 Ollama 名稱
	err "請自行取得 $1($2 位元組)放到 $MODELS:來源 https://huggingface.co/$3(修訂版 $4);或執行 ollama pull $5 後重跑本腳本。本腳本不會自動下載。"
}

# 處理一個模型;回 0 = 已就位(略過或剛放入),1 = 需要使用者處理(已印說明)
place_model() {
	local file=$1 size=$2 sha=$3 repo=$4 rev=$5 name=$6
	local dest="$MODELS/$file" rel manifest layer digest lsize blob
	if path_exists "$dest"; then
		if is_plain_file "$dest" && [ "$(file_size "$dest")" = "$size" ]; then
			if [ "$DRY_RUN" = 1 ]; then say "(試跑)$file:略過。"; else say "略過:$file 已在模型目錄且大小相符。"; fi
			return 0
		fi
		err "$file 已存在但大小不符或不是一般檔案,不覆蓋也不刪除。請自行移開後重跑。"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:不碰。"
		return 1
	fi
	if ! rel=$(ollama_manifest_rel "$name"); then
		err "Ollama 快取中「$name」的模型層與清單不符(雜湊或大小不同),不使用。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:需自行取得。"
		return 1
	fi
	manifest="$OLLAMA_ROOT/manifests/$rel"
	if ! is_plain_file "$manifest"; then
		err "找不到 Ollama 快取:$manifest。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:需自行取得。"
		return 1
	fi
	blob="$OLLAMA_ROOT/blobs/sha256-$sha"
	layer=$(manifest_model_layer "$manifest") || layer=""
	digest=${layer%%"$TAB"*}
	lsize=${layer#*"$TAB"}
	if [ -z "$layer" ] || [ "$digest" != "sha256:$sha" ] || [ "$lsize" != "$size" ]; then
		err "Ollama 快取中「$name」的模型層與清單不符(雜湊或大小不同),不使用。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:需自行取得。"
		return 1
	fi
	if ! path_exists "$blob"; then
		err "找不到 Ollama 快取:$blob。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:需自行取得。"
		return 1
	fi
	if ! is_plain_file "$blob" || [ "$(file_size "$blob")" != "$size" ]; then
		err "Ollama 快取中「$name」的模型層與清單不符(雜湊或大小不同),不使用。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		[ "$DRY_RUN" = 1 ] && say "(試跑)$file:需自行取得。"
		return 1
	fi
	if [ "$DRY_RUN" = 1 ]; then
		say "(試跑)$file:以 APFS clone 從 Ollama 快取放入。"
		return 0
	fi
	CUR_TMP="$MODELS/.$file.tmp.$$"
	if ! cp -c "$blob" "$CUR_TMP" 2>/dev/null; then
		cleanup
		err "無法以 APFS clone 複製 $file(模型目錄與 Ollama 快取可能不在同一個 APFS 磁碟區)。本腳本不做完整複製,請自行放入後重跑。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		return 1
	fi
	# 本函式在 || 之下被呼叫,set -e 不作用,失敗須自行判斷
	if ! mv "$CUR_TMP" "$dest"; then
		cleanup
		err "無法以 APFS clone 複製 $file(模型目錄與 Ollama 快取可能不在同一個 APFS 磁碟區)。本腳本不做完整複製,請自行放入後重跑。"
		download_hint "$file" "$size" "$repo" "$rev" "$name"
		return 1
	fi
	CUR_TMP=""
	say "已從 Ollama 快取以 APFS clone 放入:$file(不占額外空間,原檔未改動)。"
	return 0
}

# 單引號包住字串(供包裝腳本內的絕對路徑使用)
shell_quote() {
	printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

# 安裝目錄的 llm-check:absent = 不存在;replace = 有標記檔且為一般檔;refuse = 其他
exe_state() {
	if ! path_exists "$EXE"; then
		echo absent
	elif is_plain_file "$EXE" && is_plain_file "$MARKER_FILE"; then
		echo replace
	else
		echo refuse
	fi
}

# 包裝位置:absent / ours(第二行是標記的一般檔)/ occupied
wrap_state() {
	if ! path_exists "$WRAP"; then
		echo absent
	elif is_plain_file "$WRAP" && [ "$(sed -n 2p "$WRAP")" = "$WRAP_MARK" ]; then
		echo ours
	else
		echo occupied
	fi
}

check_prereqs() {
	local c ver found line
	for c in cargo rustup; do
		if ! command -v "$c" >/dev/null 2>&1; then
			if [ -x "$HOME/.cargo/bin/$c" ]; then
				PATH="$HOME/.cargo/bin:$PATH"
				export PATH
			else
				err "找不到 $c。請先依 PODCAST_STUDIO.md §7.1 安裝 rustup,再重跑本腳本。"
				exit 1
			fi
		fi
	done
	ver=$(sed -n 's/^channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$REPO/rust-toolchain.toml" | head -n 1)
	found=0
	if [ -n "$ver" ]; then
		while IFS= read -r line; do
			case "$line" in "$ver"-*) found=1 ;; esac
		done <<EOF
$(rustup toolchain list 2>/dev/null || true)
EOF
	fi
	if [ "$found" != 1 ]; then
		err "rustup 尚未安裝 rust-toolchain.toml 指定的工具鏈 $ver。本腳本不連網、不代為安裝;請自行執行 rustup toolchain install $ver 後重跑。"
		exit 1
	fi
	TOOLCHAIN=$ver
	if ! command -v cmake >/dev/null 2>&1; then
		err "找不到 cmake。建置內建引擎需要 CMake,本腳本不代為安裝。"
		exit 1
	fi
	if ! xcode-select -p >/dev/null 2>&1; then
		err "找不到 Xcode Command Line Tools(xcode-select -p 失敗),請先安裝後重跑。"
		exit 1
	fi
}

# 安裝路徑上的每一層若已存在,必須是目錄;回 1 表示有被非目錄占用者(已印訊息)
check_dirs() {
	local d
	for d in "$HOME/.local" "$HOME/.local/share" "$HOME/.local/share/podcast-studio" "$INSTALL_DIR" "$MODELS" "$BIN_DIR"; do
		if path_exists "$d" && [ ! -d "$d" ]; then
			err "$d 已存在但不是目錄,不覆蓋,已中止。"
			return 1
		fi
	done
	return 0
}

refuse_exe_msg() {
	err "$EXE 已存在,但不是本腳本先前安裝的一般檔(缺少標記檔 $MARKER_FILE,或它是目錄、符號連結),不覆蓋,已中止。"
}

wrap_occupied_msg() {
	err "$WRAP 已存在且不是本腳本建立的檔案,不覆蓋。可直接執行 $EXE。"
}

path_reminder() {
	case ":$PATH:" in
		*":$BIN_DIR:"*) ;;
		*) err "提醒:PATH 不含 $BIN_DIR,請以完整路徑執行,或自行把它加入 PATH(本腳本不改 shell 設定檔)。" ;;
	esac
}

# 讀清單並逐一處理模型;回 0 = 全部就位
process_models() {
	local list_exe=$1 list_dir=$2 out parsed missing=0 file size sha repo rev name
	out=$("$list_exe" list --models-dir "$list_dir" 2>/dev/null) || true
	if ! parsed=$(printf '%s\n' "$out" | parse_list); then
		err "無法從 $list_exe list 讀出模型清單,已中止。"
		exit 1
	fi
	while IFS="$TAB" read -r file size sha repo rev name; do
		place_model "$file" "$size" "$sha" "$repo" "$rev" "$name" </dev/null || missing=1
	done <<EOF
$parsed
EOF
	return "$missing"
}

dry_run() {
	local state list_exe="" list_dir
	say "(試跑)只檢查、不寫入任何檔案。"
	check_prereqs
	say "(試跑)前置檢查通過:cargo、rustup、工具鏈 $TOOLCHAIN、cmake、Xcode Command Line Tools。"
	check_dirs || true
	state=$(exe_state)
	case "$state" in
		absent) say "(試跑)執行檔 $EXE:放入。" ;;
		replace) say "(試跑)執行檔 $EXE:替換。" ;;
		*)
			refuse_exe_msg
			say "(試跑)執行檔 $EXE:不碰。"
			;;
	esac
	case "$(wrap_state)" in
		occupied)
			wrap_occupied_msg
			say "(試跑)包裝腳本 $WRAP:不碰。"
			;;
		*) say "(試跑)包裝腳本 $WRAP:寫入。" ;;
	esac
	path_reminder
	if [ -n "${LLM_INSTALL_EXE:-}" ]; then
		list_exe=$LLM_INSTALL_EXE
	elif [ -f "$BUILT" ] && [ -x "$BUILT" ]; then
		list_exe=$BUILT
	else
		say "(試跑)找不到現成的 llm-check 執行檔($BUILT),無法讀出模型清單;實際安裝時會先建置再讀清單。"
		exit 0
	fi
	# list 需要一個已存在的目錄;模型目錄還不存在時改用 repo 根目錄(只取清單行,不看狀態行)
	if [ -d "$MODELS" ]; then list_dir=$MODELS; else list_dir=$REPO; fi
	process_models "$list_exe" "$list_dir" || true
	exit 0
}

main() {
	local a sys arch state src_exe rc problem=0 wrap verify_out bad
	DRY_RUN=0
	for a in "$@"; do
		case "$a" in
			--dry-run) DRY_RUN=1 ;;
			--help | -h)
				usage
				exit 0
				;;
			*)
				err "未知的參數:$a"
				usage >&2
				exit 2
				;;
		esac
	done

	sys=$(uname -s)
	arch=$(uname -m)
	if [ "$sys" != Darwin ] || [ "$arch" != arm64 ]; then
		err "本腳本只支援 Apple Silicon(arm64)的 macOS,偵測到:$sys $arch。"
		exit 2
	fi

	REPO=$(cd "$(dirname "$0")/.." && pwd)
	cd "$REPO"
	INSTALL_DIR="$HOME/.local/share/podcast-studio/llm"
	EXE="$INSTALL_DIR/llm-check"
	MODELS="$INSTALL_DIR/models"
	MARKER_FILE="$INSTALL_DIR/.installed-by-podcast-studio"
	BIN_DIR="$HOME/.local/bin"
	WRAP="$BIN_DIR/llm-check"
	OLLAMA_ROOT="${OLLAMA_MODELS:-$HOME/.ollama/models}"
	BUILT="${CARGO_TARGET_DIR:-$REPO/target}/release/llm-check"

	if [ "$DRY_RUN" = 1 ]; then
		dry_run
	fi

	check_prereqs
	check_dirs || exit 1
	state=$(exe_state)
	if [ "$state" = refuse ]; then
		refuse_exe_msg
		exit 1
	fi

	if [ -n "${LLM_INSTALL_EXE:-}" ]; then
		err "(測試用)以 LLM_INSTALL_EXE 指定的執行檔代替建置:$LLM_INSTALL_EXE"
		src_exe=$LLM_INSTALL_EXE
	else
		say "建置 llm-check(Metal 發行建置,離線)……"
		rc=0
		cargo build --release -p llm --features metal --bin llm-check --locked --offline || rc=$?
		if [ "$rc" != 0 ]; then
			err "建置 llm-check 失敗(cargo 結束碼 $rc)。建置一律離線(--locked --offline),缺少的 crate 快取不會代為下載。"
			exit 1
		fi
		src_exe=$BUILT
	fi
	if ! is_plain_file "$src_exe"; then
		err "無法從 $src_exe list 讀出模型清單,已中止。"
		exit 1
	fi

	trap cleanup EXIT
	trap 'cleanup; exit 1' INT TERM HUP
	mkdir -p "$MODELS"
	if [ "$state" = absent ] && ! path_exists "$MARKER_FILE"; then
		printf '%s\n' "$MARKER_TEXT" >"$MARKER_FILE"
	fi
	CUR_TMP="$INSTALL_DIR/.llm-check.tmp.$$"
	cp "$src_exe" "$CUR_TMP"
	chmod 755 "$CUR_TMP"
	mv -f "$CUR_TMP" "$EXE"
	CUR_TMP=""
	say "已安裝執行檔:$EXE"

	process_models "$EXE" "$MODELS" || problem=2

	case "$(wrap_state)" in
		occupied)
			wrap_occupied_msg
			[ "$problem" = 0 ] && problem=1
			;;
		*)
			wrap=$(printf '#!/bin/sh\n%s\nexec %s "$@"\n' "$WRAP_MARK" "$(shell_quote "$EXE")")
			if is_plain_file "$WRAP" && [ -x "$WRAP" ] && [ "$(cat "$WRAP")" = "$wrap" ]; then
				say "包裝腳本已是最新:$WRAP"
			else
				mkdir -p "$BIN_DIR"
				CUR_TMP="$INSTALL_DIR/.llm-check-wrapper.tmp.$$"
				printf '%s\n' "$wrap" >"$CUR_TMP"
				chmod 755 "$CUR_TMP"
				mv -f "$CUR_TMP" "$WRAP"
				CUR_TMP=""
				say "已寫入包裝腳本:$WRAP"
			fi
			;;
	esac
	path_reminder

	if [ "$problem" = 2 ]; then
		err "執行檔已就位,但模型尚未齊全;依上方說明放入後重跑本腳本即可(可重複執行)。"
		exit 3
	fi

	say "核對模型檔 SHA-256(llm-check verify)……"
	rc=0
	verify_out=$("$EXE" verify --models-dir "$MODELS") || rc=$?
	printf '%s\n' "$verify_out"
	if [ "$rc" != 0 ]; then
		while IFS= read -r bad; do
			[ -n "$bad" ] || continue
			err "$bad 與清單的 SHA-256 不符。不符的模型檔仍可能被 generate 載入(載入前只核對大小),請把它移出 $MODELS 後重跑本腳本;本腳本不移動也不刪除它。"
		done <<EOF
$(printf '%s\n' "$verify_out" | parse_verify_mismatch)
EOF
		err "llm-check verify 未全部相符,請依上方訊息處理後重跑。"
		exit 3
	fi
	if [ "$problem" != 0 ]; then
		exit 3
	fi
	say "完成:llm-check 位於 $EXE,兩個模型核對相符。用法見 PODCAST_STUDIO.md §7.1。"
	exit 0
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
	main "$@"
fi
