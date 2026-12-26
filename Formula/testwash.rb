class Testwash < Formula
  desc "Fast, zero-LLM, cross-language test-weakening CI gate"
  homepage "https://github.com/Echolonius/testwash"
  version "0.14.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-macos-arm64.tar.gz"
      sha256 "50b76657b76f80094cbf3b5986db354e434ead5041b5f6529ffb32f3598c5230"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-aarch64.tar.gz"
      sha256 "48048550a4eeb21b2a9b2f84e9a97bd00701d261a5b362d0f3e25e77c2de595a"
    end
    on_intel do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-x86_64.tar.gz"
      sha256 "16fe62310414c801efa48bfec8581a3c80f81871b4b74c873b90b7aaae4b6a79"
    end
  end

  def install
    bin.install "testwash"
  end

  test do
    output = shell_output("#{bin}/testwash --version")
    assert_match "testwash #{version}", output
  end
end
