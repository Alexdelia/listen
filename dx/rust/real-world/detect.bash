findings=$(awk -f @program@ "$1" "$1")
if [[ -n ${findings} ]]; then
	echo "${findings}" >&2
	exit 1
fi
