function set_words(text, set,    word_list, count, position) {
	count = split(text, word_list, " ")
	for (position = 1; position <= count; position++) {
		set[word_list[position]] = 1
	}
}

function basename(path,    part_list, count) {
	count = split(path, part_list, "/")
	return part_list[count]
}

function binary_name(path,    name) {
	name = basename(path)
	sub(/-[0-9a-f]{16}$/, "", name)
	return name
}

function normalize(path,    part_list, stack, count, position, depth, result) {
	count = split(path, part_list, "/")
	for (position = 1; position <= count; position++) {
		if (part_list[position] == "" || part_list[position] == ".") {
			continue
		}
		if (part_list[position] != "..") {
			stack[++depth] = part_list[position]
		} else if (depth > 0) {
			depth--
		}
	}
	for (position = 1; position <= depth; position++) {
		result = result "/" stack[position]
	}
	return result == "" ? "/" : result
}

function root_from(variable) {
	return ENVIRON[variable] == "" ? "" : normalize(ENVIRON[variable])
}

function under(path, root) {
	return root != "" && (path == root || index(path, root "/") == 1)
}

function quoted(text, position,    found, count) {
	while (match(text, /"([^"\\]|\\.)*"/)) {
		found = substr(text, RSTART + 1, RLENGTH - 2)
		text = substr(text, RSTART + RLENGTH)
		if (++count == position) {
			return found
		}
	}
	return ""
}

function descriptor_base(args,    open) {
	if (match(args, /^([0-9]+|AT_FDCWD)<\/[^>]*>, /)) {
		open = index(args, "<")
		return substr(args, open + 1, RLENGTH - open - 3)
	}
	return ""
}

function capture(text, pattern, prefix, suffix) {
	if (!match(text, pattern)) {
		return ""
	}
	return substr(text, RSTART + length(prefix), RLENGTH - length(prefix) - length(suffix))
}
