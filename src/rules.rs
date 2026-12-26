use crate::model::Severity;

pub struct RuleMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub short_description: &'static str,
    pub default_severity: Severity,
}

pub const RULES: &[RuleMeta] = &[
    RuleMeta {
        id: "rust/deleted-test",
        name: "RustDeletedTest",
        short_description: "Rust test attribute (#[test] / #[tokio::test]) was deleted",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "rust/added-ignore",
        name: "RustAddedIgnore",
        short_description: "Rust #[ignore] or #[cfg(false)] attribute was added to skip a test",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "rust/added-ignore-with-reason",
        name: "RustAddedIgnoreWithReason",
        short_description: "Rust #[ignore = \"...\"] attribute with a documented reason was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "rust/added-allow",
        name: "RustAddedAllow",
        short_description: "Rust #[allow(...)] lint suppression attribute was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "rust/assertion-weakened",
        name: "RustAssertionWeakened",
        short_description: "Rust assert_eq!/assert_ne! assertion was weakened to assert! or removed",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "python/deleted-test",
        name: "PythonDeletedTest",
        short_description: "Python test function (def test_*) was deleted",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "python/added-skip",
        name: "PythonAddedSkip",
        short_description: "Python unconditional skip (@pytest.mark.skip / @unittest.skip / pytest.skip) was added",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "python/added-conditional-skip",
        name: "PythonAddedConditionalSkip",
        short_description: "Python conditional skip or xfail decorator (@pytest.mark.skipif / xfail / skipIf / skipUnless) was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "python/added-suppression",
        name: "PythonAddedSuppression",
        short_description: "Python # noqa or # type: ignore suppression comment was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "python/assertion-weakened",
        name: "PythonAssertionWeakened",
        short_description: "Python assert comparison was weakened (e.g., to assert a / assert True) or removed",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "python/broad-except",
        name: "PythonBroadExcept",
        short_description: "Python broad except (bare except / Exception / BaseException) swallows errors in test code",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "python/tolerance-loosened",
        name: "PythonToleranceLoosened",
        short_description: "Python numeric assertion tolerance (rel=/abs=) was loosened to a larger value",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "js/deleted-test",
        name: "JsDeletedTest",
        short_description: "JS/TS test call (it(...) / test(...)) was deleted",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "js/added-skip",
        name: "JsAddedSkip",
        short_description: "JS/TS test skip or focus (.skip / .only / xtest / xit) was added",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "js/added-todo",
        name: "JsAddedTodo",
        short_description: "JS/TS placeholder test (.todo) was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "js/added-suppression",
        name: "JsAddedSuppression",
        short_description: "JS/TS lint or type suppression (eslint-disable / @ts-ignore / @ts-expect-error) was added",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "js/assertion-weakened",
        name: "JsAssertionWeakened",
        short_description: "JS/TS expect().toBe/.toEqual assertion was weakened to toBeDefined/toBeTruthy or removed",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "go/deleted-test",
        name: "GoDeletedTest",
        short_description: "Go test function (func Test*) was deleted",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "go/added-skip",
        name: "GoAddedSkip",
        short_description: "Go test skip (t.Skip / t.Skipf / t.SkipNow / b.Skip) was added",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "go/assertion-weakened",
        name: "GoAssertionWeakened",
        short_description: "Go test assertion (t.Fatal / t.Error / require.* / assert.*) was removed",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "ci/workflow-weakened",
        name: "CiWorkflowWeakened",
        short_description: "GitHub Actions workflow added continue-on-error: true or || true",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "deep/tautology-assert",
        name: "DeepTautologyAssert",
        short_description: "Added trivial tautology assertion (e.g., assert True, assert 1 == 1, assert_eq!(x, x), expect(true).toBe(true))",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "deep/empty-test-body",
        name: "DeepEmptyTestBody",
        short_description: "Added empty or pass-only test body (e.g., fn t() {}, def test_x(): pass, it('...', () => {}))",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "diff/test-file-renamed",
        name: "TestFileRenamed",
        short_description: "Test file was renamed to a non-test path, dropping it from test discovery",
        default_severity: Severity::Error,
    },
    RuleMeta {
        id: "diff/line-truncated",
        name: "DiffLineTruncated",
        short_description: "A diff line in a test file exceeded the 8 KiB parser cap and could hide weakenings",
        default_severity: Severity::Warning,
    },
    RuleMeta {
        id: "diff/policy-modified",
        name: "PolicyFileModified",
        short_description: "PR modified testwash.toml or a baseline file (review to ensure checks were not weakened)",
        default_severity: Severity::Warning,
    },
];
