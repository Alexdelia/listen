function report(who, kind, name, subject) {
	finding[who ": " kind " " name " " subject] = 1
}

function is_cwd_relative(base, args) {
	return base == "" || args ~ /^AT_FDCWD/
}

function is_write(name, args) {
	if (name in write_name) {
		return 1
	}
	return name ~ /^open(at2?)?$/ && args ~ /O_(WR|RDWR|CREAT|TRUNC|APPEND|TMPFILE)/
}

function write_allowed(path) {
	if (path in device || under(path, "/dev/pts") || under(path, target)) {
		return 1
	}
	return under(path, tmp) && !under(path, source)
}

function in_data(raw, path, cwd_relative,    dir) {
	for (dir in data) {
		if (cwd_relative && (raw == dir || index(raw, dir "/") == 1 || raw == "./" dir || index(raw, "./" dir "/") == 1)) {
			return 1
		}
		if (under(path, source "/" dir)) {
			return 1
		}
	}
	return 0
}

function check_path(who, pid, name, args, raw, base,    path) {
	if (raw == "") {
		return
	}
	path = resolve(pid, base, raw)
	if (under(path, home) && !under(path, home "/.terminfo")) {
		report(who, "home", name, path)
	}
	if (in_data(raw, path, is_cwd_relative(base, args))) {
		report(who, "data", name, path)
	}
	if (is_write(name, args) && !write_allowed(path)) {
		report(who, "write", name, path)
	}
}

function check_address(who, name, args,    address, port) {
	if (args ~ /sa_family=AF_INET6/) {
		address = capture(args, "inet_pton\\(AF_INET6, \"[^\"]*\"", "inet_pton(AF_INET6, \"", "\"")
		port = capture(args, "sin6_port=htons\\([0-9]+\\)", "sin6_port=htons(", ")")
		if (address != "::1" && address !~ /^::ffff:127\./) {
			report(who, "network", name, "[" address "]:" port)
		}
	} else if (args ~ /sa_family=AF_INET,/) {
		address = capture(args, "inet_addr\\(\"[^\"]*\"\\)", "inet_addr(\"", "\")")
		port = capture(args, "sin_port=htons\\([0-9]+\\)", "sin_port=htons(", ")")
		if (address !~ /^127\./) {
			report(who, "network", name, address ":" port)
		}
	}
}

function program_path(pid, name, args,    path) {
	path = quoted(args, 1)
	if (name == "execveat" && path == "") {
		return descriptor_base(args)
	}
	return resolve(pid, name == "execveat" ? descriptor_base(args) : "", path)
}

function package_binary(path,    part_list, count) {
	if (!under(path, target)) {
		return 0
	}
	count = split(substr(path, length(target) + 2), part_list, "/")
	return count == 2 && part_list[2] == basename(path) && !(part_list[1] in build_dir)
}

function program_allowed(path) {
	if (!(basename(path) in allowed)) {
		return 0
	}
	return package_binary(path) || (!under(path, tmp) && !under(path, source) && !under(path, target))
}

function check_execve(pid, who, name, args,    path, test_name) {
	path = program_path(pid, name, args)
	test_name = capture(args, "\"--exact\", \"([^\"\\\\]|\\\\.)*\"", "\"--exact\", \"", "\"")
	if (who == "" && test_name != "") {
		test[pid] = binary_name(path) " " test_name
	} else if (who != "" && !program_allowed(path) && !((who, basename(path)) in reported)) {
		reported[who, basename(path)] = 1
		report(who, "program", name, path)
	}
}

function check_syscall(pid, name, args,    who) {
	who = owner(pid)
	if (name == "chdir") {
		directory[pid] = resolve(pid, "", quoted(args, 1))
	}
	if (name == "execve" || name == "execveat") {
		check_execve(pid, who, name, args)
	} else if (who == "") {
		return
	} else if (name ~ /^(connect|sendto|sendmsg|sendmmsg)$/) {
		check_address(who, name, args)
	} else if (name ~ /^(rename(at2?)?|linkat?)$/) {
		check_path(who, pid, name, args, quoted(args, 1), descriptor_base(args))
		check_path(who, pid, name, args, quoted(args, 2), "")
	} else if (name ~ /^symlink(at)?$/) {
		check_path(who, pid, name, args, quoted(args, 2), "")
	} else {
		check_path(who, pid, name, args, quoted(args, 1), descriptor_base(args))
	}
}
