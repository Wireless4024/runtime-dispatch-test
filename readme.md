# obtaining llvm-ir

```shell
cd test-ir
cargo rustc -- --emit=llvm-ir
```

update `static CODE: &CStr = ` to be output of .ll file (at target/debug/deps/test_ir-*.ll)