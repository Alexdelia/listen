status=0
trace=$(mktemp)
trap 'rm --force "${trace}"' EXIT

export REAL_WORLD_SOURCE=/build/source
export REAL_WORLD_TARGET=/build/source/target
export REAL_WORLD_TMPDIR=/build
export REAL_WORLD_HOME=/homeless
export REAL_WORLD_ALLOW_PROGRAM=
export REAL_WORLD_DATA_DIR=

test_start() {
	cat <<'TRACE'
100 clone(child_stack=NULL, flags=CLONE_CHILD_CLEARTID|CLONE_CHILD_SETTID|SIGCHLD, child_tidptr=0x1) = 101
101 chdir("/build/source/crate/phrase") = 0
101 execve("/proc/self/exe", ["/proc/self/exe", "__double-spawn", "--", "/build/source/target/debug/deps/phrase-0123456789abcdef", "--exact t::a --nocapture"], 0x1 /* 1 vars */) = 0
101 execve("/build/source/target/debug/deps/phrase-0123456789abcdef", ["/build/source/target/debug/deps/phrase-0123456789abcdef", "--exact", "t::a", "--nocapture"], 0x1 /* 1 vars */) = 0
TRACE
}

expect() {
	{
		test_start
		cat
	} >"${trace}"
	judge "$1" "$2"
}

judge() {
	local name=$1 expected=$2 actual code=0
	actual=$(real-world-detect "${trace}" 2>&1) || code=$?
	if [[ ${actual} != "${expected}" ]]; then
		printf '%s: expected\n%s\ngot\n%s\n' "${name}" "${expected}" "${actual}" >&2
		status=1
	fi
	if [[ (-n ${expected} && ${code} -ne 1) || (-z ${expected} && ${code} -ne 0) ]]; then
		echo "${name}: exit code ${code}" >&2
		status=1
	fi
}

expect 'quiet test' '' <<'TRACE'
101 openat(AT_FDCWD</build/source/crate/phrase>, "/nix/store/x-glibc/lib/libc.so.6", O_RDONLY|O_CLOEXEC) = 3</nix/store/x-glibc/lib/libc.so.6>
101 openat(AT_FDCWD</build/source/crate/phrase>, "/dev/null", O_RDWR) = 3</dev/null>
101 openat(AT_FDCWD</build/source/crate/phrase>, "/build/scratch/file", O_WRONLY|O_CREAT, 0666) = 3</build/scratch/file>
101 openat(AT_FDCWD</build/source/crate/phrase>, "/build/source/target/x", O_WRONLY|O_CREAT, 0666) = 3</build/source/target/x>
101 statx(AT_FDCWD</build/source/crate/phrase>, "/homeless/.terminfo", AT_STATX_SYNC_AS_STAT, STATX_ALL <unfinished ...>
101 connect(3<socket:[1]>, {sa_family=AF_INET, sin_port=htons(80), sin_addr=inet_addr("127.0.0.1")}, 16) = 0
101 connect(3<socket:[1]>, {sa_family=AF_INET6, sin6_port=htons(80), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "::1", &sin6_addr), sin6_scope_id=0}, 28) = 0
101 connect(3<socket:[1]>, {sa_family=AF_UNIX, sun_path="/run/nscd/socket"}, 110) = -1 ENOENT (No such file or directory)
100 connect(3<socket:[2]>, {sa_family=AF_INET, sin_port=htons(443), sin_addr=inet_addr("203.0.113.9")}, 16) = 0
100 openat(AT_FDCWD</build>, "/etc/x", O_WRONLY|O_CREAT, 0666) = 3</etc/x>
TRACE

expect 'network' 'phrase t::a: network connect 192.0.2.1:80
phrase t::a: network connect [2001:db8::1]:80
phrase t::a: network sendto 198.51.100.7:53' <<'TRACE'
101 connect(3<socket:[1]>, {sa_family=AF_INET, sin_port=htons(80), sin_addr=inet_addr("192.0.2.1")}, 16 <unfinished ...>
101 connect(3<socket:[1]>, {sa_family=AF_INET6, sin6_port=htons(80), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "2001:db8::1", &sin6_addr), sin6_scope_id=0}, 28) = -1 ENETUNREACH (Network is unreachable)
101 sendto(4<socket:[3]>, "x", 1, MSG_NOSIGNAL, {sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr("198.51.100.7")}, 16) = -1 ENETUNREACH (Network is unreachable)
TRACE

expect 'thread, child ordered before the parent return' 'phrase t::a: network connect 192.0.2.1:80
phrase t::a: program execve /usr/bin/git' <<'TRACE'
101 clone3({flags=CLONE_VM|CLONE_THREAD, child_tid=0x1} <unfinished ...>
102 connect(3<socket:[1]>, {sa_family=AF_INET, sin_port=htons(80), sin_addr=inet_addr("192.0.2.1")}, 16) = -1 ENETUNREACH (Network is unreachable)
101 <... clone3 resumed> => {parent_tid=[102]}, 88) = 102
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103 execve("/usr/bin/git", ["git", "--version"], 0x1 /* 1 vars */) = -1 ENOENT (No such file or directory)
TRACE

expect 'program' 'phrase t::a: program execve /nix/store/x-bash/bin/sh
phrase t::a: program execve /usr/bin/git' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103 execve("/nix/store/x-bash/bin/sh", ["sh", "-c", "true"], 0x1 /* 1 vars */) = 0
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execve("/usr/bin/git", ["git", "--version"], 0x1 /* 1 vars */) = -1 ENOENT (No such file or directory)
104 execve("/usr/local/bin/git", ["git", "--version"], 0x1 /* 1 vars */) = -1 ENOENT (No such file or directory)
TRACE

REAL_WORLD_ALLOW_PROGRAM='sh cat' expect 'allowed program' 'phrase t::a: program execve /usr/bin/git' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103 execve("/nix/store/x-bash/bin/sh", ["sh", "-c", "true"], 0x1 /* 1 vars */) = 0
103 execve("/nix/store/x-coreutils/bin/cat", ["cat"], 0x1 /* 1 vars */) = 0
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execve("/usr/bin/git", ["git", "--version"], 0x1 /* 1 vars */) = -1 ENOENT (No such file or directory)
TRACE

expect 'write' 'phrase t::a: home unlinkat /homeless/x
phrase t::a: write mkdir /etc/made
phrase t::a: write openat /build/source/crate/phrase/written.txt
phrase t::a: write openat /build/source/new.txt
phrase t::a: write rename /build/source/crate/phrase/moved
phrase t::a: write renameat2 /build/source/crate/phrase/old
phrase t::a: write unlinkat /build/source/crate/phrase/gone
phrase t::a: write unlinkat /homeless/x' <<'TRACE'
101 openat(AT_FDCWD</build/source/crate/phrase>, "written.txt", O_WRONLY|O_CREAT|O_TRUNC, 0666) = 3</build/source/crate/phrase/written.txt>
101 openat(AT_FDCWD</build/source/crate/phrase>, "../../new.txt", O_RDWR|O_CREAT, 0666) = 3</build/source/new.txt>
101 mkdir("/etc/made", 0777) = -1 EACCES (Permission denied)
101 unlinkat(AT_FDCWD</build/source/crate/phrase>, "gone", 0) = -1 ENOENT (No such file or directory)
101 unlinkat(AT_FDCWD</build/source/crate/phrase>, "/homeless/x", 0) = -1 ENOENT (No such file or directory)
101 rename("moved", "/build/scratch/moved") = 0
101 renameat2(AT_FDCWD</build/source/crate/phrase>, "old", AT_FDCWD</build/source/crate/phrase>, "/build/scratch/new", RENAME_NOREPLACE) = 0
101 openat(AT_FDCWD</build/source/crate/phrase>, "readme", O_RDONLY) = 3</build/source/crate/phrase/readme>
TRACE

expect 'home' 'phrase t::a: home newfstatat /homeless
phrase t::a: home openat /homeless/.config/x' <<'TRACE'
101 openat(AT_FDCWD</build/source/crate/phrase>, "/homeless/.config/x", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
101 newfstatat(AT_FDCWD</build/source/crate/phrase>, "/homeless/", {st_mode=S_IFDIR|0755}, 0) = 0
TRACE

REAL_WORLD_DATA_DIR='output cache' expect 'data' 'phrase t::a: data openat /build/source/cache/y
phrase t::a: data openat /build/source/crate/phrase/output/x
phrase t::a: data openat /build/source/output/z' <<'TRACE'
101 openat(AT_FDCWD</build/source/crate/phrase>, "./output/x", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
101 openat(AT_FDCWD</build/source/crate/phrase>, "/build/source/output/z", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
101 openat(AT_FDCWD</build/source/crate/phrase>, "../../cache/y", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
101 openat(AT_FDCWD</build/source/crate/phrase>, "outputs/x", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
TRACE

expect 'sendmsg and sendmmsg' 'phrase t::a: network sendmmsg 198.51.100.8:53
phrase t::a: network sendmsg 198.51.100.7:53
phrase t::a: network sendmsg [2001:db8::2]:53' <<'TRACE'
101 sendmsg(4<socket:[3]>, {msg_name={sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr("198.51.100.7")}, msg_namelen=16, msg_iov=[{iov_base="x", iov_len=1}], msg_iovlen=1, msg_flags=0}, MSG_NOSIGNAL) = -1 ENETUNREACH (Network is unreachable)
101 sendmsg(4<socket:[3]>, {msg_name={sa_family=AF_INET6, sin6_port=htons(53), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "2001:db8::2", &sin6_addr), sin6_scope_id=0}, msg_namelen=28, msg_iov=[{iov_base="x", iov_len=1}], msg_iovlen=1, msg_flags=0}, 0) = -1 ENETUNREACH (Network is unreachable)
101 sendmmsg(4<socket:[3]>, [{msg_hdr={msg_name={sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr("198.51.100.8")}, msg_namelen=16, msg_iov=[{iov_base="x", iov_len=1}], msg_iovlen=1, msg_flags=0}, msg_len=1}], 1, MSG_NOSIGNAL) = -1 ENETUNREACH (Network is unreachable)
101 sendmsg(4<socket:[3]>, {msg_name=NULL, msg_namelen=0, msg_iov=[{iov_base="x", iov_len=1}], msg_iovlen=1, msg_flags=0}, 0) = 1
TRACE

expect 'ipv4-mapped ipv6' 'phrase t::a: network connect [::ffff:1.2.3.4]:80' <<'TRACE'
101 connect(3<socket:[1]>, {sa_family=AF_INET6, sin6_port=htons(80), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "::ffff:1.2.3.4", &sin6_addr), sin6_scope_id=0}, 28) = -1 ENETUNREACH (Network is unreachable)
101 connect(3<socket:[1]>, {sa_family=AF_INET6, sin6_port=htons(80), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "::ffff:127.0.0.1", &sin6_addr), sin6_scope_id=0}, 28) = 0
TRACE

expect 'execveat' 'phrase t::a: program execveat /build/source/crate/phrase/tool
phrase t::a: program execveat /usr/bin/curl' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103 execveat(AT_FDCWD</build/source/crate/phrase>, "tool", ["tool"], 0x1 /* 1 vars */, 0) = -1 ENOENT (No such file or directory)
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execveat(5</usr/bin/curl>, "", ["curl"], 0x1 /* 1 vars */, AT_EMPTY_PATH) = 0
TRACE

REAL_WORLD_ALLOW_PROGRAM='sh' expect 'allowed program under a writable root' 'phrase t::a: program execve /build/scratch/sh' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103 execve("/build/scratch/sh", ["sh"], 0x1 /* 1 vars */) = 0
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 105
105 execve("/nix/store/x-bash/bin/sh", ["sh"], 0x1 /* 1 vars */) = 0
TRACE

for refused in target/debug/deps/sh target/debug/build/x/sh target/sh target/deps/sh target/build/sh target/.fingerprint/sh target/incremental/sh target/examples/sh target/debug/../deps/sh; do
	normalized=$(realpath --canonicalize-missing --no-symlinks "/build/source/${refused}")
	REAL_WORLD_ALLOW_PROGRAM='sh' expect "allowed program at ${refused}" "phrase t::a: program execve ${normalized}" <<TRACE
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execve("/build/source/${refused}", ["sh"], 0x1 /* 1 vars */) = 0
TRACE
done

REAL_WORLD_ALLOW_PROGRAM='sh' expect 'package binary in the profile output dir' 'phrase t::a: program execve /build/source/target/debug/other' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execve("/build/source/target/debug/sh", ["sh", "--help"], 0x1 /* 1 vars */) = 0
104 execve("/build/source/target/release/sh", ["sh", "--help"], 0x1 /* 1 vars */) = 0
104 execve("/build/source/target/debug/other", ["other"], 0x1 /* 1 vars */) = 0
TRACE

REAL_WORLD_ALLOW_PROGRAM='g++' expect 'package binary with a regex character in its name' 'phrase t::a: program execve /build/source/target/debug/gxx' <<'TRACE'
101 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 104
104 execve("/build/source/target/debug/g++", ["g++"], 0x1 /* 1 vars */) = 0
104 execve("/build/source/target/debug/gxx", ["gxx"], 0x1 /* 1 vars */) = 0
TRACE

expect 'pseudo-terminal' 'phrase t::a: write openat /dev/sda' <<'TRACE'
101 openat(AT_FDCWD</build/source/crate/phrase>, "/dev/ptmx", O_RDWR|O_NOCTTY) = 3</dev/ptmx>
101 openat(AT_FDCWD</build/source/crate/phrase>, "/dev/pts/7", O_RDWR|O_NOCTTY) = 4</dev/pts/7>
101 openat(AT_FDCWD</build/source/crate/phrase>, "/dev/sda", O_WRONLY) = -1 EACCES (Permission denied)
TRACE

expect 'write relative to a descriptor' 'phrase t::a: write openat /build/source/crate/phrase/x' <<'TRACE'
101 openat(5</build/source/crate/phrase>, "x", O_WRONLY|O_CREAT, 0666) = 3</build/source/crate/phrase/x>
TRACE

REAL_WORLD_DATA_DIR='output' expect 'data relative to a descriptor' 'phrase t::a: data openat /build/source/crate/phrase/output/x
phrase t::a: data openat /build/source/output' <<'TRACE'
101 unlinkat(7</build/scratch>, "output", AT_REMOVEDIR) = 0
101 openat(7</build/scratch>, "output", O_RDONLY|O_DIRECTORY|O_CLOEXEC) = 8</build/scratch/output>
101 openat(AT_FDCWD</build/source/crate/phrase>, "output/x", O_RDONLY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
101 openat(9</build/source>, "output", O_RDONLY|O_DIRECTORY|O_CLOEXEC) = -1 ENOENT (No such file or directory)
TRACE

cat >"${trace}" <<'TRACE'
100   clone(child_stack=NULL, flags=CLONE_CHILD_CLEARTID|CLONE_CHILD_SETTID|SIGCHLD, child_tidptr=0x1) = 101
101   chdir("/build/source/crate/phrase") = 0
101   execve("/build/source/target/debug/deps/phrase-0123456789abcdef", ["/build/source/target/debug/deps/phrase-0123456789abcdef", "--exact", "t::a", "--nocapture"], 0x1 /* 1 vars */) = 0
101   connect(3<socket:[1]>, {sa_family=AF_INET, sin_port=htons(80), sin_addr=inet_addr("192.0.2.1")}, 16) = -1 ENETUNREACH (Network is unreachable)
101   clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 103
103   execve("/usr/bin/git", ["git", "--version"], 0x1 /* 1 vars */) = -1 ENOENT (No such file or directory)
TRACE
judge 'pid padded by strace' 'phrase t::a: network connect 192.0.2.1:80
phrase t::a: program execve /usr/bin/git'

{
	echo '100 openat(AT_FDCWD</build>, "/etc/x", O_RDONLY) = 3</etc/x>'
} >"${trace}"
judge 'no test attributed' 'real-world: no test was attributed, the trace holds no execve with --exact'

: >"${trace}"
judge 'empty trace' 'real-world: no test was attributed, the trace holds no execve with --exact'

exit "${status}"
