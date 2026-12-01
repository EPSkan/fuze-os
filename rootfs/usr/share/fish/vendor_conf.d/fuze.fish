# Fuze OS: fish as the terminal's interactive shell (ADR 0019). Ghostty starts it; the login
# shell stays bash. A user's own ~/.config/fish/config.fish runs after this and wins.
status is-interactive; or return

# Colors are terminal color names, never values: they follow the theme's terminal palette, so
# they turn with dark and light like the rest. Duotone: depth, not hues.
set -g fish_color_normal normal
set -g fish_color_command brwhite --bold
set -g fish_color_keyword brwhite
set -g fish_color_param normal
set -g fish_color_option white
set -g fish_color_quote white
set -g fish_color_redirection brwhite --bold
set -g fish_color_end brwhite --bold
set -g fish_color_error red --underline
set -g fish_color_comment brblack --italics
set -g fish_color_operator white
set -g fish_color_escape white
set -g fish_color_autosuggestion brblack
set -g fish_color_cwd brwhite --bold
set -g fish_pager_color_prefix brwhite --bold
set -g fish_pager_color_completion normal
set -g fish_pager_color_description brblack
set -g fish_pager_color_selected_background --background=brblack

set -q FUZE_PATH; or set -gx FUZE_PATH /usr/share/fuze

if command -q starship
    set -l config_home ~/.config
    set -q XDG_CONFIG_HOME; and set config_home $XDG_CONFIG_HOME
    if not set -q STARSHIP_CONFIG; and not test -e $config_home/starship.toml
        set -l prompt starship-text.toml
        if set -q TERM_PROGRAM; and test "$TERM_PROGRAM" = ghostty; and not set -q SSH_CONNECTION
            set prompt starship.toml
        end
        set -gx STARSHIP_CONFIG $FUZE_PATH/terminal/$prompt
    end
    starship init fish | source
end

# The Fuze head, the time and the date (fuze greeting) in a new local Ghostty, when
# terminal.greeting is on. `fuze appearance` sets __fuze_mode on a mode switch: every fish
# that greeted repaints its head in the new color, where it stands on screen.
function fish_greeting
    fuze greeting; and set -g __fuze_greeted 1
end

function __fuze_recolor --on-variable __fuze_mode
    set -q __fuze_greeted; and fuze greeting --recolor
end

# A mistyped command gets the answer fuze gives to one it does not know, in the user's language.
function fish_command_not_found
    fuze i18n tr -- "Unknown command '{command}'" command=$argv[1] >&2
end

# Didier's name, typed in the terminal, calls him as the launcher does.
function didier
    fuze didier
end
