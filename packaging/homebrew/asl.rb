# 📌 scripts/generate_manifests.py で自動生成（手編集時は再生成に注意）
class Asl < Formula
  desc "A small, cooking-themed programming language for learning"
  homepage "https://aurorasauce.vercel.app"
  version "2.71.0"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-go-darwin-arm64"
      sha256 "caaeafde96ba1d843cd3c15e89cfad9426382d354b332d96f7fa1274043d9774"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-go-linux-arm64"
      sha256 "4aa453754284c70d2be6f7123ad730f2c82e991f0d8d5bb8f47d88bb2f6a0259"
    end

    on_intel do
      url "https://github.com/aurora-sauce/aurorasauce/releases/download/v2.71.0/asl-go-linux-amd64"
      sha256 "e7073c9a7e33bb35abecc55df6cee598517dec3ca74c2557f1ae28cfcd3db017"
    end
  end

  def install
    binary = if OS.mac?
      "asl-go-darwin-arm64"
    elsif Hardware::CPU.arm?
      "asl-go-linux-arm64"
    else
      "asl-go-linux-amd64"
    end
    bin.install binary => "asl"
  end

  test do
    assert_match "asl #{version}", shell_output("#{bin}/asl --version")
  end
end
