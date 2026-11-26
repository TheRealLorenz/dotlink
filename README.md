# dotlink [![crates.io](https://img.shields.io/crates/v/dotlink)](https://crates.io/crates/dotlink) ![ci](https://github.com/TheRealLorenz/dotlink/actions/workflows/ci.yaml/badge.svg)

A simple program that can help you link all your dotfiles in place. 

Supports multiple presets, in order to avoid linking every file in every machine.

## Features!

- **Simple** configuration file (TOML).
- Ability to have **multiple presets** for different machines.
- **Cross-Platform** (Unix and Windows).
- Doesn't overwrite links or files.
- If a link alreay exists, checks if it points to the right file.

## A real life use case (simplicity showcase)

I've setup my own [dotfiles](https://github.com/TheRealLorenz/dotfiles.git) repo with a [dotlink.toml](https://github.com/TheRealLorenz/dotfiles/blob/main/dotlink.toml) file.

In my case i simply clone the repo and run dotlink inside of it.

```bash
$ git clone https://github.com/TheRealLorenz/dotfiles.git
$ cd dotfiles
$ dotlink -p macOS
```

The program automatically picks up the config file inside the **current working directory** and links everything!

## How does it work?

dotlink relies on a config file, named `dotlink.toml`.

In the config file you can specify multiple presets, where every presets is a vector of entries.

Presets are top level keys of the config file, written as `[[presets.preset_name]]`.

There is one type of entry:

```toml
[[presets.preset_name]]
names = ['foo']                       # File name (or a list of file names)
to = '/path/to/destination'           # Destination directory
rename = 'foo2'                       # Link name (optional, defaults to the file name)
                                      # If `names` is a list, `rename` must be a list of the same length.
```

`names` accepts either a single string or a list of strings. `rename` is optional and, when given, must have the same number of entries as `names`, mapping positionally.

The program then simply symlinks every file specified by `names` to the corresponding `to`, using `rename` as the link name when provided.

### Presets example

```toml
[[presets.linux-wayland]]
names = [
  'sway',
  'sov',
  'zsh',
  'nushell',
  'waybar'
]
to = '~/.config'

[[presets.linux-wayland]]
names = 'rc.zsh'
to = '~/'
rename = '.zshrc'

[[presets.linux-wayland]]
names = 'tmux.conf'
to = '~/'
rename = '.tmux.conf'

[[presets.linux-xorg]]
names = [
  'i3',
  'polybar',
  'zsh',
  'nushell'
]
to = '~/.config'

[[presets.linux-xorg]]
names = 'rc.zsh'
to = '~/'
rename = '.zshrc'

[[presets.linux-xorg]]
names = 'tmux.conf'
to = '~/'
rename = '.tmux.conf' 

[[presets.server]]
names = 'tmux.conf'
to = '~/'
rename = '.tmux.conf'

[[presets.macOS]]
names = 'zsh'
to = '~/.config'

[[presets.macOS]]
names = 'rc.zsh'
to = '~/'
rename = '.zshrc'

[[presets.macOS]]
names = 'tmux.conf'
to = '~/'
rename = '.tmux.conf'

[[presets.macOS]]
names = 'nushell'
to = '~/Application Support'

```

The example above defines 4 **presets**: **linux-wayland**, **linux-xorg**, **server**, **macOS**.
  
## Usage

Running `dotlink -h` will show the help message
```
Usage: dotlink [OPTIONS] [PATH]

Arguments:
  [PATH]  

Options:
  -p, --preset <PRESET>  Which preset to use [default: default]
  -l, --list             List available presets
  -F, --file <FILE>      Custom config file location
      --dry-run          Run dotlink in dry-run mode
  -h, --help             Print help

```

> `PATH` represents the **path to the dotfiles**. Defaults to the **current working directory**.

## Installing

### From crates.io

Simply run

```bash
$ cargo install dotlink
```

### Manual

Clone the repository

```bash
$ git clone https://github.com/TheRealLorenz/dotlink
```

Install with [Cargo](https://docs.rs/cargo/latest/cargo/)

```bash
$ cargo install --path dotlink
```

## Planned features

- Manage linked files.
- Force linking.
