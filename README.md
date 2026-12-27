DeepSea
=======

<img src="doc/deepsea/gpui/logo-02.svg" width="100" height="100" alt="DeepSea ring-shark logo">

DeepSea is a native Windows/Linux network analysis workbench that reuses the
Wireshark v5.0.1 engine (`sharkd`, epan, wiretap, dumpcap) through a Rust + GPUI
frontend. It keeps the upstream dissectors, file formats, profiles, plugins,
menus and shortcuts compatible. The Qt build in this tree remains the upstream
reference; the GPUI frontend is developed incrementally on
`deepsea/gpui-development`.

![DeepSea compact workbench, dark theme](doc/deepsea/gpui/screenshots/compact-dark.png)

Current status, verified checks and known gaps are in
[doc/deepsea/gpui/STATUS.md](doc/deepsea/gpui/STATUS.md). The architecture and
dependency constraints are in [doc/deepsea/gpui/ADR-001.md](doc/deepsea/gpui/ADR-001.md),
the feature register in [doc/deepsea/gpui/FEATURE-PARITY.md](doc/deepsea/gpui/FEATURE-PARITY.md),
and the task book in [tasks/gpui-todo.md](tasks/gpui-todo.md).

### Build and run the GPUI frontend

The frontend lives in `gpui/` and is pinned to Rust 1.101.0 and GPUI 0.3.0
(`gpui/Cargo.lock`). Use a separate target directory and one compiler job on
small machines:

```sh
cd gpui
export RUSTUP_TOOLCHAIN=1.101.0-x86_64-unknown-linux-gnu
CARGO_TARGET_DIR=/path/to/deepsea-target CARGO_BUILD_JOBS=1 \
  cargo build -p deepsea-app --offline
```

Run it against a real `sharkd` binary and a capture file:

```sh
DEEPSEA_SHARKD=/path/to/wireshark/run/sharkd \
  /path/to/deepsea-target/debug/deepsea test/captures/dns-mdns.pcap
```

Run the tests with the same engine:

```sh
cd gpui
DEEPSEA_SHARKD=/path/to/wireshark/run/sharkd CARGO_BUILD_JOBS=1 \
  cargo test --workspace --offline
```

### Command line

```
deepsea [options] [capture-file]
  --theme=dark|light        Obsidian or Porcelain theme for this session
  --mode=compact|professional|focus
  --density=compact|standard|comfortable
  --layout=A|B|C|D          Packet list / protocol tree / bytes arrangement
```

Session flags override the saved preferences for that run only; changes made in
the UI are saved to `$DEEPSEA_GPUI_CONFIG`, otherwise
`%APPDATA%\deepsea\gpui-preferences.json` on Windows or
`${XDG_CONFIG_HOME:-$HOME/.config}/deepsea/gpui-preferences.json` elsewhere.
Theme, mode, density, layout and the last view are stored independently.

### Workbench and shortcuts

- **Compact** (default): icon rail, Open/Start/Stop/Options toolbar, display
  filter and overflow menu. **Professional**: the 11 original menu groups in the
  titlebar, text sidebar and saved filter chips. **Focus**: filter, capture
  state and Stop, no sidebar or toolbar.
- **Layouts**: A = list over side-by-side protocol tree and bytes; B = vertical
  stack; C = list left, detail pane right; D = bottom drawer with Protocol
  tree / Bytes tabs.
- **Density**: compact, standard and comfortable row heights.
- **Menus**: the hamburger or F10 opens the full state-aware menu panel; bare
  Alt also recalls it (on X11 the window needs keyboard focus, as on a normal
  desktop). Escape closes menus and dialogs.
- **Display filter**: as you type, field names from the engine are suggested
  for the current word (Tab or click accepts); applied filters are remembered
  newest first and Up/Down in the filter field walks them. ☆ pins the current
  filter as a favorite; History lists favorites and recent filters.
- **Packet comments**: with a frame selected, "Add packet comment…"
  (Edit menu or command palette) appends a comment through the engine; the
  list shows a ✎ flag and the details pane shows the comment text. The engine
  can only append comments, so there is no edit or delete yet.
- **Shortcuts**: Ctrl+O Open, Ctrl+F Focus display filter, Ctrl+Shift+F Clear
  filter, Ctrl+K Capture Options (reserved), Ctrl+Shift+K Command palette,
  Ctrl+T Toggle theme, Ctrl+G Go to frame, Ctrl+Q Quit, Up/Down and
  PageUp/PageDown step frames and pages. On macOS use Cmd instead of Ctrl.

Screenshots of the three modes in both themes, layouts, preferences, menus and
command palette are in [doc/deepsea/gpui/screenshots/](doc/deepsea/gpui/screenshots/).

### Current limitations

Live capture (`dumpcap`, interfaces, extcap) is not implemented in the GPUI
frontend yet; capture buttons report their unavailable state instead of faking
results. Windows native acceptance (PE build, titlebar Snap/DPI/system menu,
Npcap capture and six native screenshots) is still pending; see
[doc/deepsea/gpui/STATUS.md](doc/deepsea/gpui/STATUS.md).

### Data, profiles and attribution

DeepSea uses Wireshark v5.0.1 as its engine and remains under GPL-2.0-or-later
with the upstream notices preserved. Profiles, color filters and capture files
are handled by the upstream engine and tools (`sharkd`, `dumpcap`, `tshark`);
the GPUI frontend only stores its own UI preferences in the JSON file above.
GPUI is Apache-2.0; dependency licenses are pinned in `gpui/Cargo.lock`.
Original DeepSea ring-shark artwork is in
[doc/deepsea/gpui/spec/design](https://github.com/unraveltao/DeepSea) and
rendered by `gpui/crates/deepsea-app/src/logo.rs`.

General Information
-------------------

Wireshark is a network traffic analyzer, or "sniffer", for Linux, macOS,
\*BSD and other Unix and Unix-like operating systems and for Windows.
It uses Qt, a graphical user interface library, and libpcap and npcap as
packet capture and filtering libraries.

The Wireshark distribution also comes with TShark, which is a
line-oriented sniffer (similar to Sun's snoop or tcpdump) that uses the
same dissection, capture-file reading and writing, and packet filtering
code as Wireshark, and with editcap, which is a program to read capture
files and write the packets from that capture file, possibly in a
different capture file format, and with some packets possibly removed
from the capture.

The official home of Wireshark is https://www.wireshark.org.

The latest distribution can be found in the subdirectory https://www.wireshark.org/download


Installation
------------

The Wireshark project builds and tests regularly on the following platforms:

  - Linux (Ubuntu)
  - Microsoft Windows
  - macOS / {Mac} OS X

Official installation packages are available for Microsoft Windows and
macOS.

It is available as either a standard or add-on package for many popular
operating systems and Linux distributions including Debian, Ubuntu, Fedora,
CentOS, RHEL, Arch, Gentoo, openSUSE, FreeBSD, DragonFly BSD, NetBSD, and
OpenBSD.

Additionally it is available through many third-party packaging systems
such as pkgsrc, OpenCSW, Homebrew, and MacPorts.

It should run on other Unix-ish systems without too much trouble.

In some cases the current version of Wireshark might not support your
operating system. This is the case for Windows XP, which is supported by
Wireshark 1.10 and earlier. In other cases the standard package for
Wireshark might simply be old. This is the case for Solaris and HP-UX.

Python 3 is needed to build Wireshark. AsciiDoctor is required to build
the documentation, including the man pages. Perl and flex are required
to generate some of the source code.

You must therefore install Python 3, AsciiDoctor, and GNU "flex" (vanilla
"lex" won't work) on systems that lack them. You might need to install
Perl as well.

Full installation instructions can be found in the INSTALL file and in the
Developer's Guide at https://www.wireshark.org/docs/wsdg_html_chunked/

See also the appropriate README._OS_ files for OS-specific installation
instructions.

Usage
-----

In order to capture packets from the network, you need to make the
dumpcap program set-UID to root or you need to have access to the
appropriate entry under `/dev` if your system is so inclined (BSD-derived
systems, and systems such as Solaris and HP-UX that support DLPI,
typically fall into this category).  Although it might be tempting to
make the Wireshark and TShark executables setuid root, or to run them as
root please don't.  The capture process has been isolated in dumpcap;
this simple program is less likely to contain security holes and is thus
safer to run as root.

Please consult the man page for a description of each command-line
option and interface feature.


Multiple File Types
-------------------

Wireshark can read packets from a number of different file types.  See
the Wireshark man page or the Wireshark User's Guide for a list of
supported file formats.

Wireshark can transparently read compressed versions of any of those files if
the required compression library was available when Wireshark was compiled.
Currently supported compression formats are:

- GZIP
- LZ4
- ZSTD

GZIP and LZ4 (when using independent blocks, which is the default) support
fast random seeking, which offers much better GUI performance on large files.
Any of these compression formats can be disabled at compile time by passing
the corresponding option to cmake, i.e., `cmake -DENABLE_ZLIB=OFF`,
`cmake -DENABLE_LZ4=OFF`, or `cmake -DENABLE_ZSTD=OFF`.

Although Wireshark can read AIX iptrace files, the documentation on
AIX's iptrace packet-trace command is sparse.  The `iptrace` command
starts a daemon which you must kill in order to stop the trace. Through
experimentation it appears that sending a HUP signal to that iptrace
daemon causes a graceful shutdown and a complete packet is written
to the trace file. If a partial packet is saved at the end, Wireshark
will complain when reading that file, but you will be able to read all
other packets.  If this occurs, please let the Wireshark developers know
at wireshark-dev@wireshark.org; be sure to send us a copy of that trace
file if it's small and contains non-sensitive data.

Support for Lucent/Ascend products is limited to the debug trace output
generated by the MAX and Pipeline series of products.  Wireshark can read
the output of the `wandsession`, `wandisplay`, `wannext`, and `wdd`
commands.

Wireshark can also read dump trace output from the Toshiba "Compact Router"
line of ISDN routers (TR-600 and TR-650). You can telnet to the router
and start a dump session with `snoop dump`.

CoSine L2 debug output can also be read by Wireshark. To get the L2
debug output first enter the diags mode and then use
`create-pkt-log-profile` and `apply-pkt-lozg-profile` commands under
layer-2 category. For more detail how to use these commands, you
should examine the help command by `layer-2 create ?` or `layer-2 apply ?`.

To use the Lucent/Ascend, Toshiba and CoSine traces with Wireshark, you must
capture the trace output to a file on disk.  The trace is happening inside
the router and the router has no way of saving the trace to a file for you.
An easy way of doing this under Unix is to run `telnet <ascend> | tee <outfile>`.
Or, if your system has the "script" command installed, you can save
a shell session, including telnet, to a file. For example to log to a file
named tracefile.out:

~~~
$ script tracefile.out
Script started on <date/time>
$ telnet router
..... do your trace, then exit from the router's telnet session.
$ exit
Script done on <date/time>
~~~


Name Resolution
---------------

Wireshark will attempt to use reverse name resolution capabilities
when decoding IPv4 and IPv6 packets.

If you want to turn off name resolution while using Wireshark, start
Wireshark with the `-n` option to turn off all name resolution (including
resolution of MAC addresses and TCP/UDP/SMTP port numbers to names) or
with the `-N mt` option to turn off name resolution for all
network-layer addresses (IPv4, IPv6, IPX).

You can make that the default setting by opening the Preferences dialog
using the Preferences item in the Edit menu, selecting "Name resolution",
turning off the appropriate name resolution options, and clicking "OK".


SNMP
----

Wireshark can do some basic decoding of SNMP packets; it can also use
the libsmi library to do more sophisticated decoding by reading MIB
files and using the information in those files to display OIDs and
variable binding values in a friendlier fashion.  CMake  will automatically
determine whether you have the libsmi library on your system.  If you
have the libsmi library but _do not_ want Wireshark to use it, you can run
cmake with the `-DENABLE_SMI=OFF` option.

How to Report a Bug
-------------------

Wireshark is under constant development, so it is possible that you will
encounter a bug while using it. Please report bugs at https://gitlab.com/wireshark/wireshark/-/issues.
Be sure you enter into the bug:

1. The complete build information from the "About Wireshark"
   item in the Help menu or the output of `wireshark -v` for
   Wireshark bugs and the output of `tshark -v` for TShark bugs;

2. If the bug happened on Linux, the Linux distribution you were
   using, and the version of that distribution;

3. The command you used to invoke Wireshark, if you ran
   Wireshark from the command line, or TShark, if you ran
   TShark, and the sequence of operations you performed that
   caused the bug to appear.

If the bug is produced by a particular trace file, please be sure to
attach to the bug a trace file along with your bug description.  If the
trace file contains sensitive information (e.g., passwords), then please
do not send it.

If Wireshark died on you with a 'segmentation violation', 'bus error',
'abort', or other error that produces a UNIX core dump file, you can
help the developers a lot if you have a debugger installed.  A stack
trace can be obtained by using your debugger ('gdb' in this example),
the wireshark binary, and the resulting core file.  Here's an example of
how to use the gdb command 'backtrace' to do so.

~~~
$ gdb wireshark core
(gdb) backtrace
..... prints the stack trace
(gdb) quit
$
~~~

The core dump file may be named "wireshark.core" rather than "core" on
some platforms (e.g., BSD systems).  If you got a core dump with
TShark rather than Wireshark, use "tshark" as the first argument to
the debugger; the core dump may be named "tshark.core".

License
-------

Wireshark is distributed under the GNU GPLv2. See the file COPYING for
the full text of the license. When in doubt the full text is the legally
binding part. These notes are just to make it easier for people that are not
familiar with the GPLv2.

There are no restrictions on its use. There are restrictions on its distribution
in source or binary form.

Most parts of Wireshark are covered by a "GPL version 2 or later" license.
Some files are covered by different licenses that are compatible with
the GPLv2.

As a notable exception, some utilities distributed with the Wireshark source are
covered by other licenses that are not themselves directly compatible with the
GPLv2. This is OK, as only the tools themselves are licensed this way, the
output of the tools is not considered a derived work, and so can be safely
licensed for Wireshark's use. An incomplete selection of these tools includes:
 - the pidl utility (tools/pidl) is licensed under the GPLv3+.

Parts of Wireshark can be built and distributed as libraries. These
parts are still covered by the GPL, and NOT by the Lesser General Public
License or any other license.

If you integrate all or part of Wireshark into your own application and you
opt to publish or release it then the combined work must be released under
the terms of the GPLv2.


Disclaimer
----------

There is no warranty, expressed or implied, associated with this product.
Use at your own risk.


Gerald Combs <gerald@wireshark.org>

Gilbert Ramirez <gram@alumni.rice.edu>

Guy Harris <gharris@sonic.net>
