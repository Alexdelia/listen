BEGIN {
	set_words(ENVIRON["REAL_WORLD_ALLOW_PROGRAM"], allowed)
	set_words(ENVIRON["REAL_WORLD_DATA_DIR"], data)
	set_words("creat rename renameat renameat2 link linkat symlink symlinkat mkdir mkdirat mknod mknodat rmdir unlink unlinkat truncate chmod fchmodat fchmodat2 chown lchown fchownat utimes futimesat utimensat setxattr lsetxattr removexattr lremovexattr", write_name)
	set_words("/dev/null /dev/full /dev/zero /dev/random /dev/urandom /dev/tty /dev/ptmx", device)
	set_words("deps build .fingerprint incremental examples", build_dir)
	source = root_from("REAL_WORLD_SOURCE")
	target = root_from("REAL_WORLD_TARGET")
	tmp = root_from("REAL_WORLD_TMPDIR")
	home = root_from("REAL_WORLD_HOME")
}

{
	rest = $0
	sub(/^[0-9]+ +/, "", rest)
	if (match(rest, /^[a-z_0-9]+\(/)) {
		check_syscall($1, substr(rest, 1, RLENGTH - 1), substr(rest, RLENGTH + 1))
	}
}

END {
	if (length(test) == 0) {
		finding["real-world: no test was attributed, the trace holds no execve with --exact"] = 1
	}
	PROCINFO["sorted_in"] = "@ind_str_asc"
	for (line in finding) {
		print line
	}
}
