# 📌 scripts/generate_manifests.py で自動生成（手編集時は再生成に注意）
class AslRust < Formula
  desc "A small, cooking-themed programming language for learning (Rust runtime)"
  homepage "https://aurorasauce.vercel.app"
  version "2.71.0"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-rust-darwin-arm64"
      sha256 "c29b01cfd3c2866175ab79507e0377ae86d145a38f43e4d7ef5be66e7a54c08e"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-rust-linux-arm64"
      sha256 "afcf6653b2e6333d9c5cee2a5bfecc41002cc9a66015d9700a3fd10b36b1f451"
    end

    on_intel do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-rust-linux-amd64"
      sha256 "03c27b853675aa3aba9a86c1987e89a8f3e6314615fe6f6a1420da374d283e1e"
    end
  end

  def install
    binary = if OS.mac?
      "asl-rust-darwin-arm64"
    elsif Hardware::CPU.arm?
      "asl-rust-linux-arm64"
    else
      "asl-rust-linux-amd64"
    end
    bin.install binary => "asl-rust"
  end

  test do
    assert_match "asl #{version}", shell_output("#{bin}/asl-rust --version")
  end
end
