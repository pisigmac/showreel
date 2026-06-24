class Showreel < Formula
  desc "Terminal-to-cinema demo recorder with AI editing"
  homepage "https://showreel.dev"
  url "https://github.com/vikasbudde/showreel/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "PLACEHOLDER_SHA256_GET_FROM_RELEASE"
  license "MIT"
  head "https://github.com/vikasbudde/showreel.git", branch: "main"

  livecheck do
    url :stable
    regex(/^v?(\d+(?:\.\d+)+)$/i)
  end

  depends_on "rust" => :build
  depends_on "node" => :build
  depends_on "ffmpeg"
  depends_on "chromium" => :optional

  on_macos do
    depends_on arch: :arm64 if Hardware::CPU.arm?
  end

  on_linux do
    depends_on "pkg-config" => :build
    depends_on "fontconfig"
    depends_on "libx11"
    depends_on "libxcb"
  end

  def install
    # Build Rust binary
    system "cargo", "install", *std_cargo_args(path: ".")

    # Build dashboard
    cd "dashboard" do
      system "npm", "install"
      system "npm", "run", "build"
    end

    # Install dashboard assets
    (share/"showreel").install "dashboard/dist"
    (share/"showreel").install "migrations"
    (share/"showreel").install "config/default.toml"

    # Install shell completions
    bash_completion.install "completions/showreel.bash" => "showreel"
    zsh_completion.install "completions/_showreel"
    fish_completion.install "completions/showreel.fish"

    # Install man page
    man1.install "docs/showreel.1"
  end

  def post_install
    # Create config directory
    (etc/"showreel").mkpath
    (var/"showreel/captures").mkpath

    # Write default config if not exists
    config_path = etc/"showreel/config.toml"
    unless config_path.exist?
      config_path.write <<~TOML
        [capture.browser]
        headless = true
        viewport_width = 1920
        viewport_height = 1080
        fps = 30

        [export]
        ffmpeg_path = "#{Formula["ffmpeg"].opt_bin}/ffmpeg"
        default_profile = "fullhd"

        [server]
        bind_host = "127.0.0.1"
        api_prefix = "/api/v1"
      TOML
    end
  end

  service do
    run [opt_bin/"showreel", "dashboard", "--port", "8080"]
    keep_alive true
    log_path var/"log/showreel.log"
    error_log_path var/"log/showreel.error.log"
    environment_variables PATH: std_service_path_env
    working_dir var/"showreel"
  end

  test do
    # Test version
    assert_match version.to_s, shell_output("#{bin}/showreel --version")

    # Test config init
    system "#{bin}/showreel", "config", "init"
    assert_path_exists testpath/".config/showreel/config.toml"

    # Test health endpoint (if server can start briefly)
    pid = fork do
      exec "#{bin}/showreel", "dashboard", "--port", "18080"
    end
    sleep 2
    
    output = shell_output("curl -s http://127.0.0.1:18080/api/v1/health")
    assert_match "ok", output
  ensure
    Process.kill("TERM", pid) if pid
    Process.wait(pid) if pid
  end
end
