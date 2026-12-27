class Testwash < Formula
  desc "Fast, zero-LLM, cross-language test-weakening CI gate using tree-sitter"
  homepage "https://echolonius.github.io/testwash/"
  version "0.16.4"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v0.16.4/testwash-macos-arm64.tar.gz"
      sha256 "e3e20d8abaf9b1b718f2a1695be3e71d512eb8d2761beb4af1c5052099281de0"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Echolonius/testwash/releases/download/v0.16.4/testwash-linux-x86_64.tar.gz"
      sha256 "e1657389ccadf894a99de25fd300323bdc9699ed46832d42de18abb7e95540ee"
    end
    on_arm do
      url "https://github.com/Echolonius/testwash/releases/download/v0.16.4/testwash-linux-aarch64.tar.gz"
      sha256 "dfa55fc78740e1183169d988dd9d92550e5475c4bfa8ecc42e5a92a5745a5371"
    end
  end

  def install
    bin.install "testwash"
  end

  test do
    assert_match "testwash", shell_output("#{bin}/testwash --demo 2>&1", 1)
  end
end
