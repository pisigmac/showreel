_showreel() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    opts="capture process export dashboard config ci-capture gpu-benchmark audio-devices --help --version"

    case "${prev}" in
        capture)
            local capture_opts="--mode --output --audio --duration"
            COMPREPLY=( $(compgen -W "${capture_opts}" -- ${cur}) )
            return 0
            ;;
        process)
            local process_opts="--captions --detect-scenes"
            COMPREPLY=( $(compgen -W "${process_opts}" -- ${cur}) )
            return 0
            ;;
        export)
            local export_opts="--format --profile --watermark --gpu --with-audio"
            COMPREPLY=( $(compgen -W "${export_opts}" -- ${cur}) )
            return 0
            ;;
        dashboard)
            local dashboard_opts="--port"
            COMPREPLY=( $(compgen -W "${dashboard_opts}" -- ${cur}) )
            return 0
            ;;
        config)
            local config_opts="show init"
            COMPREPLY=( $(compgen -W "${config_opts}" -- ${cur}) )
            return 0
            ;;
        --mode)
            local modes="browser terminal"
            COMPREPLY=( $(compgen -W "${modes}" -- ${cur}) )
            return 0
            ;;
        --format)
            local formats="mp4 gif webm"
            COMPREPLY=( $(compgen -W "${formats}" -- ${cur}) )
            return 0
            ;;
        --profile)
            local profiles="twitter github producthunt fullhd"
            COMPREPLY=( $(compgen -W "${profiles}" -- ${cur}) )
            return 0
            ;;
        *)
            ;;
    esac

    COMPREPLY=( $(compgen -W "${opts}" -- ${cur}) )
    return 0
}

complete -F _showreel showreel
