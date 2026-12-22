RGIT — BUILDING A GIT IMPLEMENTATION IN RUST Step-by-step development
roadmap =================================

PROJECT GOAL

Build rgit: a Rust command-line version-control system that can read and
write repositories compatible with standard Git, without shelling out to
Git and without using git2/libgit2.

Use Rust libraries for low-level primitives (hashing, compression, CLI
parsing, etc.), but implement the repository formats, object model,
index, references, diff/merge logic, and transport behavior yourself.

IMPORTANT SCOPE NOTES

-   Git compatibility is a large target. Implement it incrementally.
-   Start with SHA-1 repositories; add SHA-256 repository support later.
-   Git’s object formats and index/pack formats are binary formats. Do
    not treat them as ordinary text files.
-   Git has many edge cases. Define a supported subset for each
    milestone and expand it with tests.
-   Never overwrite user files or destroy uncommitted changes without
    explicit safeguards.
-   Do not use the Git executable as an implementation shortcut. It is
    useful as an external compatibility oracle in tests, not as a
    runtime dependency.

SUGGESTED INITIAL DEPENDENCIES

-   clap (derive): command-line argument parsing.
-   sha1: SHA-1 hashing for traditional repositories.
-   flate2: zlib compression/decompression.
-   thiserror: defining structured errors.
-   anyhow: application-level error propagation.
-   hex: hexadecimal object-ID formatting/parsing.
-   chrono: timestamps and timezone formatting, if desired.
-   walkdir: recursive directory traversal, if desired.
-   tempfile: isolated temporary repositories in tests.
-   tracing and tracing-subscriber: diagnostics and logging.
-   serde and toml: optional configuration support; not required for
    Git’s core repository formats.

Do not add every dependency immediately. Add dependencies when a phase
needs them. Avoid using git2/libgit2.

REPOSITORY STRUCTURE

rgit/ Cargo.toml src/ main.rs lib.rs (recommended: expose core logic for
integration tests) prelude.rs (small set of frequently used imports)
cli/ mod.rs commands.rs repository/ mod.rs init.rs discover.rs config.rs
objects/ mod.rs object.rs blob.rs tree.rs commit.rs tag.rs database.rs
oid.rs index/ mod.rs entry.rs read.rs write.rs refs/ mod.rs head.rs
reference.rs update.rs working_tree/ mod.rs scan.rs status.rs
checkout.rs diff/ mod.rs myers.rs format.rs merge/ mod.rs merge_base.rs
three_way.rs transport/ mod.rs protocol.rs packfile.rs pkt_line.rs
tests/ repository_tests.rs object_tests.rs index_tests.rs
commit_tests.rs compatibility_tests.rs

This is a suggested layout, not a requirement. Keep modules cohesive and
avoid creating empty abstractions before they are needed.

PHASE 0 — PROJECT FOUNDATION

Milestone 0.1: Create and build the Rust project - [ ] Create the Cargo
package named rgit. - [ ] Decide whether core logic lives in lib.rs and
CLI wiring lives in main.rs. - [ ] Add dependencies gradually. - [ ]
Ensure cargo build succeeds. - [ ] Ensure cargo test succeeds. - [ ] Add
rustfmt formatting and clippy checks to your routine.

Milestone 0.2: Define project-wide conventions - [ ] Choose a consistent
error strategy. - [ ] Define a Git object ID type rather than passing
raw strings everywhere. - [ ] Decide how repository paths are
represented. - [ ] Keep filesystem operations behind small, testable
functions. - [ ] Use Result for recoverable failures; avoid panics for
user input or I/O. - [ ] Add unit tests beside modules and integration
tests under tests/. - [ ] Add a README describing the supported Git
feature subset.

Acceptance criteria: - The project builds and tests cleanly. - A simple
rgit –help command runs. - Errors are printed clearly and do not produce
unexplained panics.

PHASE 1 — COMMAND-LINE INTERFACE

Milestone 1.1: Set up command parsing - [ ] Define the top-level CLI
parser with clap. - [ ] Add a subcommand enum. - [ ] Add an initial
version command. - [ ] Add an initial help/usage description. - [ ]
Parse arguments separately from command execution.

Milestone 1.2: Establish command dispatch - [ ] Route each subcommand to
a dedicated function. - [ ] Keep CLI parsing out of repository/object
implementation modules. - [ ] Return errors to one top-level reporting
location. - [ ] Add tests for valid and invalid command arguments.

Initial commands to reserve: - [ ] init - [ ] hash-object - [ ]
cat-file - [ ] add - [ ] status - [ ] write-tree - [ ] commit - [ ]
log - [ ] branch - [ ] switch - [ ] diff - [ ] tag - [ ] merge - [ ]
remote - [ ] fetch - [ ] pull - [ ] push - [ ] clone

Acceptance criteria: - rgit –help and rgit –version work. - Unknown
commands and missing arguments produce useful errors.

PHASE 2 — REPOSITORY INITIALIZATION AND DISCOVERY

Milestone 2.1: Implement rgit init - [ ] Determine the target directory
(current directory by default). - [ ] Refuse unsafe initialization when
an incompatible .git path exists. - [ ] Create the .git directory. - [ ]
Create objects/ and objects/info/. - [ ] Create objects/pack/. - [ ]
Create refs/heads/ and refs/tags/. - [ ] Create HEAD as a symbolic
reference to refs/heads/main. - [ ] Create a valid initial config
file. - [ ] Create description if your chosen repository layout uses
it. - [ ] Do not create a branch ref until the first commit unless
intentionally matching another behavior. - [ ] Print the repository
path.

Milestone 2.2: Discover an existing repository - [ ] Start at the
current directory or supplied path. - [ ] Walk parent directories
looking for .git. - [ ] Support a .git directory first. - [ ] Later
consider a .git file that points to a separate git directory. - [ ]
Resolve the worktree root and Git directory separately. - [ ] Return a
clear error if no repository is found.

Milestone 2.3: Repository configuration - [ ] Read and parse the Git
config format you support. - [ ] Support core.repositoryformatversion. -
[ ] Support core.filemode and core.bare where applicable. - [ ] Support
user.name and user.email for commit identity. - [ ] Preserve unknown
config entries when editing config. - [ ] Define precedence if you later
support system/global/local config.

Tests: - [ ] Initialize a repository in a temporary directory. - [ ]
Verify expected directories and files. - [ ] Verify HEAD points to
refs/heads/main. - [ ] Verify repository discovery from a nested
directory. - [ ] Verify errors for malformed or missing repository
metadata.

Acceptance criteria: - rgit init creates a repository that standard Git
recognizes.

PHASE 3 — OBJECT IDENTIFIERS AND OBJECT DATABASE

Milestone 3.1: Implement object IDs - [ ] Create an Oid type with
parsing, formatting, equality and hashing. - [ ] Validate the expected
hexadecimal length for SHA-1 (40 characters). - [ ] Convert between
hexadecimal text and raw 20-byte IDs. - [ ] Avoid confusing an object
ID’s textual form with its binary form. - [ ] Keep the hash algorithm
explicit so SHA-256 can be added later.

Milestone 3.2: Understand Git object framing - [ ] Construct the
uncompressed object header: “ \0”. - [ ] Append the raw object
content. - [ ] Hash the header and content together. - [ ] Confirm size
is the number of content bytes, not characters. - [ ] Compress the
complete framed object using zlib. - [ ] Store by object ID:
objects/first-two-hex/rest-of-hex.

Milestone 3.3: Write objects - [ ] Implement a generic object write
function. - [ ] Accept object type and raw content bytes. - [ ]
Calculate the object ID. - [ ] Create the fan-out directory if needed. -
[ ] Write compressed bytes safely. - [ ] Avoid corrupting an existing
object. - [ ] Return the resulting Oid.

Milestone 3.4: Read objects - [ ] Resolve an Oid to its loose-object
path. - [ ] Read and zlib-decompress the object. - [ ] Parse the header
up to the NUL byte. - [ ] Parse and validate object type and declared
size. - [ ] Verify decompressed content length. - [ ] Optionally re-hash
content to detect corruption. - [ ] Return type and content
separately. - [ ] Report missing, malformed, truncated and corrupt
objects.

Milestone 3.5: Implement plumbing commands - [ ] rgit hash-object . - [
] Add a write option to store the object. - [ ] Add a stdin option if
desired. - [ ] rgit cat-file -t to print object type. - [ ] rgit
cat-file -s to print object size. - [ ] rgit cat-file -p to display a
readable representation. - [ ] Handle abbreviated object IDs only after
full IDs work.

Tests: - [ ] Compare blob hashes with standard Git. - [ ] Test empty
files and binary files. - [ ] Test files containing NUL bytes and
non-UTF-8 data. - [ ] Test missing and corrupt object files. - [ ]
Verify objects written by rgit can be read by standard Git. - [ ] Verify
objects written by standard Git can be read by rgit.

Acceptance criteria: - Loose blobs are byte-for-byte Git-compatible in
framing and hash. - rgit can read and write loose objects.

PHASE 4 — BLOBS, TREES AND DIRECTORY SNAPSHOTS

Milestone 4.1: Blob support - [ ] Treat blob content as arbitrary
bytes. - [ ] Do not store filenames inside blobs. - [ ] Add tests for
text, binary and empty blobs.

Milestone 4.2: Tree data model - [ ] Represent each entry’s mode, name,
object ID and object kind. - [ ] Support regular non-executable files
(100644). - [ ] Support executable files (100755). - [ ] Support
symbolic links (120000) if supported by the platform. - [ ] Support
subdirectories (40000). - [ ] Recognize gitlinks (160000) for
submodules, even if not yet fully implemented. - [ ] Encode entries as
mode, space, filename, NUL, then raw object ID bytes. - [ ] Sort entries
using Git’s tree ordering rules; directory ordering has a special
behavior and must not be approximated with arbitrary sorting. - [ ]
Parse binary tree content safely. - [ ] Reject malformed entries and
truncated object IDs.

Milestone 4.3: Build trees from the filesystem - [ ] Read directory
entries without following symlinks accidentally. - [ ] Ignore the .git
directory. - [ ] Determine file modes consistently. - [ ] Write blobs
for files. - [ ] Recursively write trees for subdirectories. - [ ]
Construct the root tree. - [ ] Handle unreadable files and filesystem
races. - [ ] Decide how ignored files will be handled later.

Milestone 4.4: Tree commands - [ ] rgit write-tree. - [ ] rgit ls-tree
. - [ ] Add recursive listing support later. - [ ] Display mode, type,
object ID and filename.

Tests: - [ ] Compare tree object IDs against standard Git. - [ ] Test
nested directories and filenames with spaces. - [ ] Test executable
files and symlinks where supported. - [ ] Test unusual filenames and
binary-safe parsing.

Acceptance criteria: - rgit can create and inspect Git-compatible tree
objects.

PHASE 5 — COMMITS AND HISTORY

Milestone 5.1: Commit representation - [ ] Store a root tree Oid. - [ ]
Store zero or more parent Oids. - [ ] Store author identity and
timestamp. - [ ] Store committer identity and timestamp. - [ ] Store the
commit message as bytes or a carefully defined text encoding. - [ ]
Parse commit headers and message. - [ ] Preserve extra headers such as
encoding and signature headers, even if signature verification is not
implemented. - [ ] Support initial commits with no parent. - [ ] Support
merge commits with multiple parents.

Milestone 5.2: Create commits - [ ] Read the current index and write its
tree. - [ ] Determine the current parent commit, if one exists. - [ ]
Obtain author and committer identity from configuration/environment. - [
] Format timestamps with timezone offsets correctly. - [ ] Construct
commit content in Git’s expected format. - [ ] Write the commit
object. - [ ] Update the current branch reference safely. - [ ] Ensure a
failed commit does not leave a branch pointing to a partial result.

Milestone 5.3: Read and display history - [ ] Implement rgit log. - [ ]
Walk parent links from HEAD. - [ ] Detect malformed history and missing
objects. - [ ] Display commit ID, author, date and message. - [ ] Add
options such as a maximum count later. - [ ] Implement rgit show for
commits, trees, blobs and tags as applicable.

Tests: - [ ] Compare commit object IDs with standard Git for controlled
test data. - [ ] Read commits created by standard Git. - [ ] Test root
commits and merge commits. - [ ] Test timestamps and timezone offsets. -
[ ] Test missing parent objects.

Acceptance criteria: - rgit creates commits recognized by standard
Git. - rgit can display a basic commit history.

PHASE 6 — INDEX AND STAGING AREA

Milestone 6.1: Understand and model the index - [ ] Create an Index
structure containing entries. - [ ] Store file metadata, mode, object
ID, stage and path. - [ ] Understand the Git index v2 binary format
first. - [ ] Account for fixed-width fields, padding and network byte
order. - [ ] Parse path names as bytes where necessary; do not assume
every path is valid UTF-8. - [ ] Validate the trailing checksum. - [ ]
Plan for later index versions and extensions.

Milestone 6.2: Read and write the index - [ ] Read .git/index if
present. - [ ] Treat a missing index as an empty index. - [ ] Parse
entries safely and check bounds. - [ ] Write entries in the required
sort order. - [ ] Add correct padding. - [ ] Write the required
checksum. - [ ] Use a temporary file and atomic replacement where
supported. - [ ] Preserve or safely handle extensions you do not
understand.

Milestone 6.3: Implement rgit add - [ ] Accept one file, multiple paths
and a directory. - [ ] Support rgit add . for the current directory. - [
] Read file bytes and create/update the blob. - [ ] Capture the file
mode. - [ ] Add or replace the matching index entry. - [ ] Handle
deleted paths and directory expansion. - [ ] Add pathspec matching
incrementally. - [ ] Do not stage .git internals.

Milestone 6.4: Implement status - [ ] Compare HEAD tree against index
for staged changes. - [ ] Compare index against working tree for
unstaged changes. - [ ] Find untracked files. - [ ] Detect additions,
modifications and deletions. - [ ] Detect type changes. - [ ] Handle
ignored paths after basic status works. - [ ] Avoid relying only on
timestamps; verify content when needed. - [ ] Format output clearly.

Milestone 6.5: Implement reset/restore basics - [ ] Implement unstaging
a path without changing its working-tree contents. - [ ] Add a safe
reset mode for the index. - [ ] Keep destructive working-tree
restoration as a separate, guarded feature. - [ ] Refuse operations that
would silently discard user work.

Tests: - [ ] Round-trip index read/write. - [ ] Compare index behavior
with standard Git. - [ ] Test staged, unstaged, untracked and deleted
files. - [ ] Test filenames with spaces and unusual bytes where
supported. - [ ] Test checksum and malformed-index failures.

Acceptance criteria: - Basic add, status and unstaging work on ordinary
repositories.

PHASE 7 — REFERENCES, HEAD AND BRANCHES

Milestone 7.1: Reference model - [ ] Parse direct references containing
an object ID. - [ ] Parse symbolic references such as ref:
refs/heads/main. - [ ] Resolve symbolic references with a recursion/loop
limit. - [ ] Support HEAD and refs/heads/*. - [ ] Distinguish a missing
branch from a malformed reference. - [ ] Support packed-refs later.

Milestone 7.2: Safely update references - [ ] Write references using a
lock file. - [ ] Avoid concurrent writers corrupting a reference. - [ ]
Verify expected old value when performing compare-and-swap updates. - [
] Clean up lock files on failure. - [ ] Follow Git’s reference naming
rules.

Milestone 7.3: Branch commands - [ ] List local branches. - [ ] Create a
branch at HEAD or a specified commit. - [ ] Delete a branch safely. - [
] Refuse deletion of the current branch. - [ ] Refuse unsafe deletion of
unmerged branches unless forced. - [ ] Display the current branch.

Milestone 7.4: Switch/checkout - [ ] Resolve the requested branch or
commit. - [ ] Detect whether the working tree has local modifications. -
[ ] Determine which files must be added, changed or removed. - [ ]
Refuse to overwrite uncommitted changes. - [ ] Update working-tree files
safely. - [ ] Update the index. - [ ] Update HEAD as a symbolic
reference for branch switches. - [ ] Support detached HEAD for commit
checkout. - [ ] Handle file/directory conflicts.

Tests: - [ ] Create, list and delete branches. - [ ] Switch between
branches with different file contents. - [ ] Test detached HEAD. - [ ]
Test dirty working-tree protection. - [ ] Test reference lock and
malformed-reference behavior.

Acceptance criteria: - Basic branch and switch operations work without
losing local changes.

PHASE 8 — WORKING-TREE SCANNING AND IGNORE RULES

Milestone 8.1: Working-tree scanner - [ ] Walk repository files while
excluding .git. - [ ] Compare paths and metadata with the index. - [ ]
Detect additions, modifications, deletions and type changes. - [ ]
Handle symlinks without accidentally traversing their targets. - [ ]
Handle permission and read errors clearly. - [ ] Consider case
sensitivity differences between platforms.

Milestone 8.2: Ignore rules - [ ] Read .gitignore files. - [ ] Support
comments and blank lines. - [ ] Support negation patterns. - [ ] Support
directory-only patterns. - [ ] Support anchored and slash-containing
patterns. - [ ] Apply nested .gitignore files at the correct directory
scope. - [ ] Consider .git/info/exclude and global excludes later. - [ ]
Test pattern precedence carefully.

Milestone 8.3: Improve status - [ ] Show branch and detached HEAD
state. - [ ] Separate staged and unstaged sections. - [ ] Show untracked
files. - [ ] Show ignored files when requested. - [ ] Add
short/porcelain output later for scripting.

Acceptance criteria: - Status is reliable for ordinary projects and
respects ignore rules.

PHASE 9 — DIFF ENGINE

Milestone 9.1: Line and byte model - [ ] Define how text files are split
into lines. - [ ] Preserve newline behavior, including a missing final
newline. - [ ] Detect binary files. - [ ] Avoid corrupting arbitrary
binary data. - [ ] Decide how invalid UTF-8 text is displayed.

Milestone 9.2: Implement Myers diff - [ ] Understand the shortest edit
script problem. - [ ] Implement the Myers algorithm. - [ ] Return
insertions, deletions and equal/context lines. - [ ] Test empty files
and identical files. - [ ] Test one-line changes and large
insertions/deletions. - [ ] Test repeated lines and ambiguous matches. -
[ ] Consider memory/time limits for large files.

Milestone 9.3: Git-style diff output - [ ] Compare working tree to
index. - [ ] Compare index to HEAD. - [ ] Compare two commits or
trees. - [ ] Display file headers and change markers. - [ ] Display
context lines. - [ ] Handle file creation and deletion. - [ ] Handle
mode changes. - [ ] Display binary-file notices. - [ ] Add rename
detection later; it is not required for the first diff version.

Commands: - [ ] rgit diff. - [ ] rgit diff –cached. - [ ] rgit diff .

Acceptance criteria: - Diff output is accurate for ordinary text changes
and does not mishandle binary files.

PHASE 10 — TAGS

Milestone 10.1: Lightweight tags - [ ] Create a tag reference pointing
to an object. - [ ] Resolve and list tags. - [ ] Delete tags safely. - [
] Validate tag names.

Milestone 10.2: Annotated tags - [ ] Create a tag object with target
object, target type, tag name, tagger and message. - [ ] Parse annotated
tag objects. - [ ] Support signing only if you later implement the
required cryptographic behavior. - [ ] Display tag targets and messages.

Acceptance criteria: - rgit can read and write lightweight and annotated
tags.

PHASE 11 — MERGE ENGINE

Milestone 11.1: Find the merge base - [ ] Traverse commit ancestry. - [
] Find the best common ancestor for two commits. - [ ] Handle histories
with multiple merge bases. - [ ] Detect already-up-to-date and
fast-forward cases. - [ ] Avoid infinite traversal on malformed graphs.

Milestone 11.2: Three-way file merge - [ ] Compare base, current branch
and incoming branch. - [ ] Identify changes made on only one side. - [ ]
Combine non-overlapping changes. - [ ] Detect overlapping edits. - [ ]
Write conflict markers for unresolved text conflicts. - [ ] Preserve the
user’s data and avoid silently choosing a side. - [ ] Handle add/add,
modify/delete and delete/modify conflicts. - [ ] Handle file/directory
conflicts. - [ ] Treat binary conflicts as unresolved rather than
attempting text merging.

Milestone 11.3: Merge state and completion - [ ] Record
merge-in-progress state. - [ ] Write conflict stages into the index
where appropriate. - [ ] Show unresolved paths in status. - [ ] Provide
a way to mark conflicts resolved. - [ ] Create a merge commit with both
parents. - [ ] Provide an abort operation that safely restores the
pre-merge state. - [ ] Handle fast-forward merges without creating
unnecessary merge commits.

Tests: - [ ] Fast-forward merge. - [ ] Non-conflicting changes on both
branches. - [ ] Same-line conflict. - [ ] Add/add and modify/delete
conflicts. - [ ] Abort merge. - [ ] Merge commit with two parents.

Acceptance criteria: - Basic three-way merges work and conflicts are
never silently discarded.

PHASE 12 — PACKFILES AND PACKED OBJECTS

Milestone 12.1: Read pack index files - [ ] Understand pack index
versions. - [ ] Parse fan-out tables. - [ ] Parse sorted object IDs and
offsets. - [ ] Validate pack index checksums. - [ ] Locate an object in
a pack.

Milestone 12.2: Read packfiles - [ ] Parse the pack signature and
version. - [ ] Parse object count. - [ ] Parse variable-length object
headers. - [ ] Decompress packed object data. - [ ] Support ordinary
packed object types. - [ ] Support OFS_DELTA and REF_DELTA. - [ ]
Reconstruct delta bases correctly. - [ ] Validate object IDs and pack
checksums. - [ ] Handle thin packs where required by the transport
workflow.

Milestone 12.3: Write packfiles - [ ] Select objects to include. - [ ]
Encode object entries. - [ ] Add delta compression where appropriate. -
[ ] Write pack trailer checksum. - [ ] Generate a matching pack index. -
[ ] Install pack and index files safely. - [ ] Avoid writing duplicate
or unreachable objects unnecessarily.

Acceptance criteria: - rgit can read packed objects from standard
repositories. - rgit can create packs that standard Git can read.

PHASE 13 — REMOTE TRANSPORT AND NETWORKING

Milestone 13.1: Packet-line format - [ ] Implement Git pkt-line length
framing. - [ ] Handle data packets and flush/delimiter/response-end
markers as needed. - [ ] Validate packet lengths and limits. - [ ]
Handle partial reads and writes. - [ ] Test malformed and truncated
streams.

Milestone 13.2: Protocol discovery - [ ] Understand smart HTTP and SSH
transport. - [ ] Implement protocol capability negotiation. - [ ] Parse
advertised references. - [ ] Support protocol v1 or v2 deliberately;
document the chosen subset. - [ ] Handle authentication errors without
exposing secrets in logs.

Milestone 13.3: Fetch - [ ] Request wanted object IDs. - [ ] Negotiate
common history where supported. - [ ] Receive pack data. - [ ] Validate
and index received objects. - [ ] Update remote-tracking references. - [
] Avoid moving local branches during fetch.

Milestone 13.4: Clone - [ ] Initialize a destination repository. - [ ]
Discover remote references. - [ ] Select the requested branch. - [ ]
Fetch required objects. - [ ] Write the working tree and index. - [ ]
Configure the origin remote. - [ ] Set up the local branch and upstream
tracking information.

Milestone 13.5: Push - [ ] Connect to receive-pack. - [ ] Advertise
update commands. - [ ] Check whether updates are fast-forward where
required. - [ ] Build and send a pack containing missing objects. - [ ]
Parse server status reports. - [ ] Update local tracking references only
after confirmed success. - [ ] Handle rejected and non-fast-forward
updates safely.

Milestone 13.6: Pull - [ ] Fetch first. - [ ] Integrate the selected
upstream branch by fast-forward or merge. - [ ] Refuse unsafe
integration when local work would be overwritten. - [ ] Clearly report
conflicts and required user actions.

Acceptance criteria: - Clone, fetch and push work against standard Git
servers for the supported protocols and authentication methods.

PHASE 14 — COMPATIBILITY, HARDENING AND RELEASE

Milestone 14.1: Compatibility matrix - [ ] Test repositories initialized
by standard Git. - [ ] Test repositories initialized by rgit. - [ ] Test
objects written by both implementations. - [ ] Test commits, trees, tags
and references in both directions. - [ ] Test packed and loose
objects. - [ ] Test repositories with unusual filenames. - [ ] Test
nested repositories and worktrees if supported. - [ ] Document
unsupported Git features.

Milestone 14.2: Reliability and security - [ ] Validate all lengths
before allocating memory. - [ ] Defend against malformed object and pack
data. - [ ] Avoid path traversal when checking out repository paths. - [
] Do not follow symlinks outside the worktree during destructive
operations. - [ ] Use lock files and atomic replacement for critical
updates. - [ ] Handle interrupted writes and disk-full errors. - [ ]
Avoid leaking credentials in errors or logs. - [ ] Add limits for
unusually large objects and protocol messages. - [ ] Fuzz parsers for
object, index, pkt-line and packfile formats. - [ ] Run tests on Linux,
Windows and macOS where possible.

Milestone 14.3: Performance - [ ] Avoid loading entire repositories into
memory unnecessarily. - [ ] Stream large object reads and writes where
practical. - [ ] Cache object lookups carefully. - [ ] Avoid rescanning
unchanged paths unnecessarily. - [ ] Benchmark status, diff, object
reads and pack operations. - [ ] Optimize only after correctness tests
exist.

Milestone 14.4: Release quality - [ ] Write installation and usage
instructions. - [ ] Document each supported command. - [ ] Provide
examples and known limitations. - [ ] Add version output. - [ ] Add
structured diagnostics and useful exit codes. - [ ] Run cargo fmt
–check. - [ ] Run cargo clippy. - [ ] Run cargo test. - [ ] Build
release binaries. - [ ] Tag the first release.

FINAL COMMAND CHECKLIST

Core repository: - [ ] rgit init - [ ] rgit status - [ ] rgit add - [ ]
rgit commit - [ ] rgit log - [ ] rgit show

Object plumbing: - [ ] rgit hash-object - [ ] rgit cat-file - [ ] rgit
write-tree - [ ] rgit ls-tree

History and working tree: - [ ] rgit diff - [ ] rgit branch - [ ] rgit
switch - [ ] rgit restore/reset (safe supported subset) - [ ] rgit tag -
[ ] rgit merge

Remote operations: - [ ] rgit remote - [ ] rgit clone - [ ] rgit fetch -
[ ] rgit pull - [ ] rgit push

RECOMMENDED FIRST DEVELOPMENT SPRINT

Do not begin with remotes, merging or packfiles. Complete this small
sequence first:

1.  Make the CLI display help and version.
2.  Implement repository discovery.
3.  Implement rgit init.
4.  Implement the Oid type.
5.  Implement Git object framing and SHA-1 hashing.
6.  Implement loose-object zlib writing.
7.  Implement loose-object reading.
8.  Implement hash-object and cat-file.
9.  Compare hashes and object reads with standard Git.
10. Add tests for empty, text and binary files.

Definition of done for the first sprint: - rgit init creates a
repository recognized by standard Git. - rgit hash-object produces the
same SHA-1 as standard Git for the same bytes. - rgit can read a loose
object written by standard Git. - standard Git can read a loose object
written by rgit. - All tests pass.

REFERENCE MATERIAL

-   Pro Git, Git Internals:
    https://git-scm.com/book/en/v2/Git-Internals-Plumbing-and-Porcelain
-   Official Git documentation: https://git-scm.com/docs
-   Git technical documentation (repository formats and protocols):
    https://git-scm.com/docs/technical
-   Rust documentation: https://doc.rust-lang.org/book/
-   Cargo documentation: https://doc.rust-lang.org/cargo/

PROJECT PRINCIPLE

Correctness before feature count. Build one subsystem at a time,
understand the format you are implementing, write tests for edge cases,
and continuously verify interoperability with standard Git. A small
compatible implementation is more valuable than a large collection of
commands that only work in simple demonstrations.
