function parent_of(pid) {
	return pid in parent ? parent[pid] : ""
}

function owner(pid) {
	while (pid != "" && !(pid in test)) {
		pid = parent_of(pid)
	}
	return pid == "" ? "" : test[pid]
}

function directory_of(pid) {
	while (pid != "" && !(pid in directory)) {
		pid = parent_of(pid)
	}
	return pid == "" ? "/" : directory[pid]
}

function resolve(pid, base, path) {
	if (path ~ /^\//) {
		return normalize(path)
	}
	return normalize((base != "" ? base : directory_of(pid)) "/" path)
}

FNR == NR {
	if ($0 ~ /^[0-9]+ +(<\.\.\. (clone3?|fork|vfork) resumed>|(clone3?|fork|vfork)\()/ && $NF ~ /^[1-9][0-9]*$/ && $(NF - 1) == "=") {
		parent[$NF] = $1
	}
	next
}
