complete -c showreel -f

complete -c showreel -n "__fish_use_subcommand" -a "capture" -d "Capture a browser or terminal session"
complete -c showreel -n "__fish_use_subcommand" -a "process" -d "Process a recording with AI effects"
complete -c showreel -n "__fish_use_subcommand" -a "export" -d "Export to MP4, GIF, or WebM"
complete -c showreel -n "__fish_use_subcommand" -a "dashboard" -d "Launch the web dashboard"
complete -c showreel -n "__fish_use_subcommand" -a "config" -d "Manage configuration"
complete -c showreel -n "__fish_use_subcommand" -a "ci-capture" -d "Run CI capture for automated demos"
complete -c showreel -n "__fish_use_subcommand" -a "gpu-benchmark" -d "Benchmark GPU encoders"
complete -c showreel -n "__fish_use_subcommand" -a "audio-devices" -d "List audio input devices"

complete -c showreel -n "__fish_seen_subcommand_from capture" -l mode -a "browser terminal" -d "Capture mode"
complete -c showreel -n "__fish_seen_subcommand_from capture" -l output -r -d "Output file path"
complete -c showreel -n "__fish_seen_subcommand_from capture" -l audio -d "Record audio narration"
complete -c showreel -n "__fish_seen_subcommand_from capture" -l duration -r -d "Capture duration in seconds"

complete -c showreel -n "__fish_seen_subcommand_from export" -l format -a "mp4 gif webm" -d "Output format"
complete -c showreel -n "__fish_seen_subcommand_from export" -l profile -a "twitter github producthunt fullhd" -d "Export profile"
complete -c showreel -n "__fish_seen_subcommand_from export" -l watermark -r -d "Add watermark text"
complete -c showreel -n "__fish_seen_subcommand_from export" -l gpu -d "Use GPU acceleration"
complete -c showreel -n "__fish_seen_subcommand_from export" -l with-audio -d "Include audio track"

complete -c showreel -n "__fish_seen_subcommand_from dashboard" -l port -r -d "Port to bind"

complete -c showreel -n "__fish_seen_subcommand_from config" -a "show init" -d "Config action"
