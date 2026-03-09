use inkwell::{
    builder::{Builder, BuilderError},
    context::Context,
    llvm_sys::core::LLVMCreateMemoryBufferWithMemoryRange,
    memory_buffer::MemoryBuffer,
    module::Module,
    targets::{InitializationConfig, Target},
    types::FunctionType,
    values::FunctionValue,
    OptimizationLevel,
};
use std::ffi::CStr;

// generated from test-ir crate
static CODE: &CStr = cr#"; ModuleID = '9p3b77o122k10tpcvi1175h14'
source_filename = "9p3b77o122k10tpcvi1175h14"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: mustprogress nofree norecurse nosync nounwind nonlazybind willreturn memory(none) uwtable
define noundef i32 @multiply(i32 noundef %a, i32 noundef %b) unnamed_addr #0 !dbg !7 {
start:
    #dbg_value(i32 %a, !14, !DIExpression(), !17)
    #dbg_value(i32 %b, !15, !DIExpression(), !17)
  %_0 = mul i32 %b, %a, !dbg !18
  ret i32 %_0, !dbg !19
}

attributes #0 = { mustprogress nofree norecurse nosync nounwind nonlazybind willreturn memory(none) uwtable "probe-stack"="inline-asm" "target-cpu"="x86-64" "target-features"="+avx,+avx2,+sse,+sse2,+sse3,+sse4.1,+sse4.2,+crc32,+ssse3,+avx,+fma,+sse,+sse2,+sse3,+sse4.1,+sse4.2,+crc32,+ssse3" }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}
!llvm.dbg.cu = !{!5}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 2, !"RtLibUseGOT", i32 1}
!2 = !{i32 7, !"Dwarf Version", i32 4}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{!"rustc version 1.96.0-nightly (b90dc1e59 2026-03-04)"}
!5 = distinct !DICompileUnit(language: DW_LANG_Rust, file: !6, producer: "clang LLVM (rustc version 1.96.0-nightly (b90dc1e59 2026-03-04))", isOptimized: true, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!6 = !DIFile(filename: "src/lib.rs/@/9p3b77o122k10tpcvi1175h14", directory: "/mnt/ssd2/work/dynobject-test/test-ir")
!7 = distinct !DISubprogram(name: "multiply", scope: !9, file: !8, line: 4, type: !10, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition | DISPFlagOptimized, unit: !5, templateParams: !16, retainedNodes: !13)
!8 = !DIFile(filename: "src/lib.rs", directory: "/mnt/ssd2/work/dynobject-test/test-ir", checksumkind: CSK_MD5, checksum: "6cebe0a9830c6afcaf2617d439667b4b")
!9 = !DINamespace(name: "test_ir", scope: null)
!10 = !DISubroutineType(types: !11)
!11 = !{!12, !12, !12}
!12 = !DIBasicType(name: "i32", size: 32, encoding: DW_ATE_signed)
!13 = !{!14, !15}
!14 = !DILocalVariable(name: "a", arg: 1, scope: !7, file: !8, line: 4, type: !12)
!15 = !DILocalVariable(name: "b", arg: 2, scope: !7, file: !8, line: 4, type: !12)
!16 = !{}
!17 = !DILocation(line: 0, scope: !7)
!18 = !DILocation(line: 5, column: 5, scope: !7)
!19 = !DILocation(line: 6, column: 2, scope: !7)
"#;

fn make_llvm_buffer(buffer: &CStr) -> MemoryBuffer {
    let memory_buffer = unsafe {
        LLVMCreateMemoryBufferWithMemoryRange(
            buffer.as_ptr() as *const _,
            buffer.count_bytes(),
            c"file.ll".as_ptr(),
            false as i32,
        )
    };
    unsafe { MemoryBuffer::new(memory_buffer) }
}

fn add_function_to_module<'c>(
    ctx: &'c Context,
    module: &Module<'c>,
    ty: FunctionType<'c>,
    build: impl FnOnce(&Builder<'c>, &FunctionValue<'c>) -> Result<(), BuilderError>,
) -> Result<(), BuilderError> {
    let builder = ctx.create_builder();
    let fnc = module.add_function("add", ty, None);
    let entry = ctx.append_basic_block(fnc, "entry");
    builder.position_at_end(entry);
    build(&builder, &fnc)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1) let LLVM know how to target the current host
    Target::initialize_native(&InitializationConfig::default()).expect("Failed to initialize native target");

    // 2) create context + parse the .ll into a Module
    let ctx = Context::create();
    /*
    let test_mod = ctx.create_module("test");

    let i32_type = ctx.i32_type();
    let s = ctx.struct_type(&[
        BasicTypeEnum::IntType(i32_type)
    ],false);

    let fn_type = i32_type.fn_type(&[i32_type.into(), i32_type.into()], false);
    add_function_to_module(&ctx, &test_mod, fn_type, |builder, func| {
        let a = func.get_nth_param(0).unwrap().into_int_value();
        let b = func.get_nth_param(1).unwrap().into_int_value();
        let sum = builder.build_int_add(a, b, "sum")?;
        builder.build_return(Some(&sum))?;
        Ok(())
    })?;

    let engine = test_mod.create_jit_execution_engine(OptimizationLevel::Aggressive)?;
    unsafe {
        let f = engine.get_function::<unsafe extern "C" fn(i32, i32) -> i32>("add")?;
        println!("{:?}", f.call(1, 2));
    }*/
    let buffer = make_llvm_buffer(CODE);
    let module = ctx
        .create_module_from_ir(buffer)
        .map_err(|e| format!("Failed to parse IR: {:?}", e))?;
    // 3) create a JIT execution engine from the module
    let execution_engine = module
        .create_jit_execution_engine(OptimizationLevel::Aggressive)
        .map_err(|e| format!("Failed to create JIT engine: {:?}", e))?;

    // 4) look up the function and call it
    unsafe {
        // Tell Rust the function signature you expect.
        type RunFn = unsafe extern "C" fn(i32, i32) -> i32;

        // `get_function` returns a `JitFunction<RunFn>` wrapper; use `.call(...)`.
        let run_fn = execution_engine
            .get_function::<RunFn>("multiply")
            .map_err(|_| "Function `multiply` not found or signature mismatch")?;

        let result = run_fn.call(2, 8);
        println!("JIT run() returned: {}", result); // expect 42
    }

    Ok(())
}
