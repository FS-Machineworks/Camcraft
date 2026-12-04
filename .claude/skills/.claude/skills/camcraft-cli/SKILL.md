---
name: camcraft-cli
description: "Drive the CamCraft CAM program from the command line with camcraft-cli: process a project to G-code, run a job script, serve MCP tools, or send tool calls to an open CamCraft window (--ui). Use when the user asks to generate, post or verify a CamCraft project, or to automate CamCraft."
---

# Working with camcraft-cli

`camcraft-cli` is the command-line door of CamCraft, a CAM program that turns
3D models into NC programs (G-code) for CNC milling machines. Use it to run
CAM jobs without a window, to drive a document through MCP tools, or to send
commands to a CamCraft window that is open on this machine.

## Pick the lane

- A whole project, start to end: `camcraft-cli process <job.camproj> -o <out.nc>`
  loads the project, generates every toolpath, posts the program and checks
  the result. Without `-o` it only generates and verifies.
- A scripted job: `camcraft-cli script <job.js>` runs a job script through the
  `cam` verbs (`cam.load`, `cam.generate`, `cam.post`, `cam.verify`,
  `cam.call`). Each change to the document goes through the undoable commands.
- An agent session on a headless document: `camcraft-cli mcp` is an MCP server
  on stdio. `camcraft-cli mcp reference` prints the full tool table.
- A window that the user has open: `camcraft-cli --ui windows` lists the
  running windows. `camcraft-cli --ui call <tool> '<json-args>'` runs one MCP
  tool in that window. The change shows at once and Ctrl+Z in the window undoes
  it. Use `--window <pid|project>` when more than one window runs.

## Read the exit code

The exit code is the verdict. Read it before you read the output.

- `0`: the job stood. The last answer (JSON) is on stdout.
- `1`: a verb, a tool or the verify report refused. The reason is on stderr.
- `2`: the command line was wrong, or a file could not be read.
- `3` (`--ui` only): no CamCraft window runs. The CLI never falls back to a
  headless document, so start the app or drop `--ui`.
- `4` (`--ui` only): the window is busy with another client. Try again later.

A refusal is a result, not a crash. CamCraft refuses a toolpath that gouges,
collides or cannot be computed in full. Report the refusal text to the user.
Do not work around it, and never edit a posted program by hand to hide it.

## Examples

```sh
# Bring a project current and post it with a post processor that you name
# (a built-in post name, or the path of a .cps file).
camcraft-cli process part.camproj -o part.nc --cps my-post.cps

# Check a project without posting it: the exit code says if it is clean.
camcraft-cli process part.camproj

# Ask which MCP tools exist, then call one of them in the open window.
camcraft-cli mcp reference
camcraft-cli --ui call <tool> '{"key": "value"}'
```

## Rules for an agent

- Ask `camcraft-cli <command> --help` when you are not sure of a flag. It prints
  the usage and runs nothing.
- Prefer `process` or `script` for repeatable work. Use `--ui` only when the
  user wants to see the change in the window.
- Never guess a tool name or its arguments: read `camcraft-cli mcp reference`.
- Keep the user's files: write a posted program to a new path unless the user
  names the file to replace.

The command reference below comes from the CLI's own help text.

## Command reference

### camcraft-cli help

```text
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js|job.camscript>
    camcraft-cli process  <job.camproj> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
    camcraft-cli <command> --help    the flags of one command
    camcraft-cli --ui [--window <pid|project>] <call <tool> [<json>] | mcp | windows>
    camcraft-cli --skill <folder|claude|copilot> install [--dir <path>] [--user] [--force]

COMMANDS:
    script    run a job script through the cam verbs (assets/scripts/
              cam.d.ts types them; every world write rides the commands)
    process   headless project processing: load, generate, and - with
              -o - post; verify's verdict is the exit code
    export-agie-inspection    write one zero-step Classic 2S inspection setup
    mcp       a Model Context Protocol server on stdio (JSON-RPC 2.0):
              an AI agent drives one headless document through tools;
              with --connect, a stdio bridge to a running app started
              with --mcp-port (the agent drives the open window live)

LIVE WINDOW:
    --ui      send MCP tool calls to a running CamCraft window, on its
              own undo history (camcraft-cli --ui --help); exit 3 when no
              window runs - it never falls back to a headless document

AI SKILL:
    --skill   install a skill that teaches an AI agent this CLI, for Claude
              Code, GitHub Copilot or a folder (camcraft-cli --skill --help)

A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. Exit: 0 stood, 1 refused, 2 usage.
```

### camcraft-cli script --help

```text
camcraft-cli script <job.js|job.camscript>

    run a job script through the cam verbs (assets/scripts/cam.d.ts
    types them; every world write rides the commands)

ARGUMENTS:
    <job.js|job.camscript>  the job file; must end in .js or .camscript

OPTIONS:
    -h, --help        print this usage and exit 0

Exit: 0 stood, 1 refused, 2 usage.
```

### camcraft-cli process --help

```text
camcraft-cli process <job.camproj> [-o <out.nc>] [--cps <name|file.cps>] [--post-option <k=v>]...

    headless project processing: load, generate, and - with -o - post;
    verify's verdict is the exit code

ARGUMENTS:
    <job.camproj>     the project to bring current

OPTIONS:
    -o, --out <out.nc>          post the program to this file
    --cps <name|file.cps>       the post to use (takes effect with -o)
    --post-option <k=v>         override a post script option (repeatable; with -o)
    -h, --help                  print this usage and exit 0

Exit: 0 stood, 1 refused, 2 usage.
```

### camcraft-cli mcp --help

```text
camcraft-cli mcp [--connect <host:port> | reference | prompt]

    a Model Context Protocol server on stdio (JSON-RPC 2.0): an AI agent
    drives one headless document through tools. Stdout carries the
    protocol, so --help prints here and does not start the server.

OPTIONS:
    --connect <host:port>   bridge stdio to a running app started with
                            --mcp-port (the agent drives the open window)
    reference               print the Markdown tool reference, generated
                            from the live tool table, and exit 0
    prompt                  print the compact prompt for a local model
                            (rules and one line per tool), and exit 0
    -h, --help              print this usage and exit 0

Exit: 0 stood, 1 session ended with an error, 2 usage.
```

### camcraft-cli export-agie-inspection --help

```text
camcraft-cli export-agie-inspection <job.camproj> <operation> <new-directory>

    Export one nominal 10 mm die opening with a 3 mm threading hole and zero working steps.
    Physical stock XY is unknown. Native length and width are zero.

OPTIONS:
    -h, --help        print this usage and exit 0
```

### camcraft-cli --ui --help

```text
camcraft-cli --ui [--window <pid|project>] <verb>

    send commands to a running CamCraft window: each call runs on the
    window's own undo history, so the change shows in the window at once
    and Ctrl+Z undoes it. Never falls back to a headless document.

VERBS:
    call <tool> [<json-args>]   one MCP tool call (the tools of
                                `camcraft-cli mcp reference`); prints the
                                tool's JSON answer
    mcp                         a stdio MCP bridge to the window
    windows                     list the link files of the running windows
                                (pid, version, project); a file that a
                                crashed window left shows too

OPTIONS:
    --window <pid|project>      the window to use, by process id or by the
                                project path it has open (needed when more
                                than one window runs)
    -h, --help                  print this usage and exit 0

The windows are found through the link files in the user's folder
(CAMCRAFT_UI_LINK_DIR overrides it). A window started with
CAMCRAFT_UI_LINK=off opens no link.

Exit: 0 stood, 1 refused, 2 usage, 3 no running window, 4 window busy.
```

### camcraft-cli --skill --help

```text
camcraft-cli --skill <folder|claude|copilot> install [--dir <path>] [--user] [--force]

    write an AI agent skill that teaches this CLI: the lanes, the exit
    codes, examples and the full help text. Writes nothing outside the
    path it prints.

TARGETS:
    folder    <dir>/SKILL.md, in the folder that --dir names (needed)
    claude    .claude/skills/camcraft-cli/SKILL.md in the current folder
              (or --dir); with --user, in the home folder instead
    copilot   .github/instructions/camcraft-cli.instructions.md in the
              current folder (or --dir), a Copilot instructions file

OPTIONS:
    --dir <path>      the folder to write into (default: the current folder)
    --user            claude only: install for the user, in ~/.claude/skills
    --force           replace a skill file that is already there
    -h, --help        print this usage and exit 0

Exit: 0 written, 1 refused (the file is there, or a write failed), 2 usage.
```
