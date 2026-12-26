class Testwash < Formula
  desc "Fast, zero-LLM, cross-language test-weakening CI gate"
  homepage "https://github.com/Echolonius/testwash"
  version "0.16.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-macos-arm64.tar.gz"
      sha256 "9923cae95361614192be3025cedf3b7e2f4030fbe94199f6366e409b0f888f7b"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-aarch64.tar.gz"
      sha256 "5bb238321f424de9aa2833d61a95466b04bb123b19dad72baaf6a46ec9e82f52"
    end
    on_intel do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-x86_64.tar.gz"
      sha256 "fe9fc8813507ab22b6d3b1c0009af77197f5386a255c42ae451cef97ad151a61"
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
