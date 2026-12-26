class Testwash < Formula
  desc "Fast, zero-LLM, cross-language test-weakening CI gate"
  homepage "https://github.com/Echolonius/testwash"
  version "0.14.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-macos-arm64.tar.gz"
      sha256 "0d65ebc6931b385e3588e52a16aeb0e2ed0c712e4ebb3f73c6eec45c4e62139c"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-aarch64.tar.gz"
      sha256 "7ed5b1cbcf4b818d2220bc1cc807b5b78e6afaa8e3b055eb6b255e67cded6cee"
    end
    on_intel do
      url "https://github.com/Echolonius/testwash/releases/download/v#{version}/testwash-linux-x86_64.tar.gz"
      sha256 "4c05c31fa97b18925838bfc455f60ad4eae3a06dbbf17cf47871d540864dec32"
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
