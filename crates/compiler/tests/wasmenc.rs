use wasm_encoder::{BlockType, Function, Ieee32, Ieee64, Instruction, MemArg, ValType};

fn wasm_instr(ins: &Instruction) -> Vec<u8> {
    let mut f: Function = Function::new(Vec::<(u32, ValType)>::new());
    f.instruction(ins);
    let body: Vec<u8> = f.into_raw_body();
    body[1..].to_vec()
}

fn ours(ins: compiler::wasmenc::Ins) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::new();
    compiler::wasmenc::encode_ins(&mut v, ins);
    v
}

fn m(align: u32, offset: u64) -> MemArg {
    MemArg {
        offset,
        align,
        memory_index: 0,
    }
}

#[test]
fn leb_encodings() {
    let mut v: Vec<u8> = Vec::new();
    compiler::wasmenc::put_uleb(&mut v, 624485);
    assert_eq!(v, vec![0xe5, 0x8e, 0x26]);

    let mut a: Vec<u8> = Vec::new();
    compiler::wasmenc::put_sleb32(&mut a, -1);
    assert_eq!(a, vec![0x7f]);

    let mut b: Vec<u8> = Vec::new();
    compiler::wasmenc::put_sleb32(&mut b, 64);
    assert_eq!(b, vec![0xc0, 0x00]);

    let mut c: Vec<u8> = Vec::new();
    compiler::wasmenc::put_sleb64(&mut c, -624485);
    assert_eq!(c, vec![0x9b, 0xf1, 0x59]);
}

#[test]
fn header_bytes() {
    let h = compiler::wasmenc::header();
    assert_eq!(h, vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);
}

#[test]
fn section_bytes() {
    let mut body: Vec<u8> = Vec::new();
    compiler::wasmenc::put_u8(&mut body, 0x01);
    let mut out: Vec<u8> = Vec::new();
    compiler::wasmenc::put_section(&mut out, 3, &body);
    assert_eq!(out, vec![0x03, 0x01, 0x01]);
}

#[test]
fn instructions_match_wasm_encoder() {
    use compiler::wasmenc::Ins;
    let cases: Vec<(Ins, Instruction<'static>)> = vec![
        (Ins::Unreachable, Instruction::Unreachable),
        (Ins::Block(0x40), Instruction::Block(BlockType::Empty)),
        (Ins::Loop(0x40), Instruction::Loop(BlockType::Empty)),
        (Ins::If(0x40), Instruction::If(BlockType::Empty)),
        (Ins::If(0x7f), Instruction::If(BlockType::Result(ValType::I32))),
        (Ins::Else, Instruction::Else),
        (Ins::End, Instruction::End),
        (Ins::Br(0), Instruction::Br(0)),
        (Ins::Br(3), Instruction::Br(3)),
        (Ins::BrIf(2), Instruction::BrIf(2)),
        (Ins::Return, Instruction::Return),
        (Ins::Call(7), Instruction::Call(7)),
        (Ins::Drop, Instruction::Drop),
        (Ins::LocalGet(4), Instruction::LocalGet(4)),
        (Ins::LocalSet(129), Instruction::LocalSet(129)),
        (Ins::GlobalGet(0), Instruction::GlobalGet(0)),
        (Ins::GlobalSet(0), Instruction::GlobalSet(0)),
        (Ins::I32Load(2, 0), Instruction::I32Load(m(2, 0))),
        (Ins::I32Load(2, 16), Instruction::I32Load(m(2, 16))),
        (Ins::I64Load(3, 8), Instruction::I64Load(m(3, 8))),
        (Ins::F32Load(2, 4), Instruction::F32Load(m(2, 4))),
        (Ins::F64Load(3, 8), Instruction::F64Load(m(3, 8))),
        (Ins::I32Load8U(0, 0), Instruction::I32Load8U(m(0, 0))),
        (Ins::I32Store(2, 0), Instruction::I32Store(m(2, 0))),
        (Ins::I64Store(3, 8), Instruction::I64Store(m(3, 8))),
        (Ins::F32Store(2, 4), Instruction::F32Store(m(2, 4))),
        (Ins::F64Store(3, 0), Instruction::F64Store(m(3, 0))),
        (Ins::I32Store8(0, 1), Instruction::I32Store8(m(0, 1))),
        (Ins::MemorySize, Instruction::MemorySize(0)),
        (Ins::MemoryGrow, Instruction::MemoryGrow(0)),
        (
            Ins::MemoryCopy,
            Instruction::MemoryCopy {
                src_mem: 0,
                dst_mem: 0,
            },
        ),
        (Ins::I32Const(0), Instruction::I32Const(0)),
        (Ins::I32Const(-1), Instruction::I32Const(-1)),
        (Ins::I32Const(624485), Instruction::I32Const(624485)),
        (Ins::I64Const(-624485), Instruction::I64Const(-624485)),
        (Ins::F32Const(0x3fc00000), Instruction::F32Const(Ieee32::new(0x3fc00000))),
        (Ins::F64Const(0x3ff8000000000000), Instruction::F64Const(Ieee64::new(0x3ff8000000000000))),
        (Ins::F32Const(-1), Instruction::F32Const(Ieee32::new(0xffffffff))),
        (Ins::F64Const(-1), Instruction::F64Const(Ieee64::new(0xffffffffffffffff))),
        (Ins::I32Eqz, Instruction::I32Eqz),
        (Ins::I32Eq, Instruction::I32Eq),
        (Ins::I32Ne, Instruction::I32Ne),
        (Ins::I32LtS, Instruction::I32LtS),
        (Ins::I32LtU, Instruction::I32LtU),
        (Ins::I32GtS, Instruction::I32GtS),
        (Ins::I32GtU, Instruction::I32GtU),
        (Ins::I32LeS, Instruction::I32LeS),
        (Ins::I32LeU, Instruction::I32LeU),
        (Ins::I32GeS, Instruction::I32GeS),
        (Ins::I32GeU, Instruction::I32GeU),
        (Ins::I32Add, Instruction::I32Add),
        (Ins::I32Sub, Instruction::I32Sub),
        (Ins::I32Mul, Instruction::I32Mul),
        (Ins::I32DivS, Instruction::I32DivS),
        (Ins::I32RemS, Instruction::I32RemS),
        (Ins::I32And, Instruction::I32And),
        (Ins::I32Or, Instruction::I32Or),
        (Ins::I32Xor, Instruction::I32Xor),
        (Ins::I32Shl, Instruction::I32Shl),
        (Ins::I32ShrS, Instruction::I32ShrS),
        (Ins::I32ShrU, Instruction::I32ShrU),
        (Ins::I64Eqz, Instruction::I64Eqz),
        (Ins::I64Eq, Instruction::I64Eq),
        (Ins::I64Ne, Instruction::I64Ne),
        (Ins::I64LtS, Instruction::I64LtS),
        (Ins::I64GtS, Instruction::I64GtS),
        (Ins::I64LeS, Instruction::I64LeS),
        (Ins::I64GeS, Instruction::I64GeS),
        (Ins::I64Add, Instruction::I64Add),
        (Ins::I64Sub, Instruction::I64Sub),
        (Ins::I64Mul, Instruction::I64Mul),
        (Ins::I64DivS, Instruction::I64DivS),
        (Ins::I64RemS, Instruction::I64RemS),
        (Ins::I64And, Instruction::I64And),
        (Ins::I64Or, Instruction::I64Or),
        (Ins::I64Xor, Instruction::I64Xor),
        (Ins::I64Shl, Instruction::I64Shl),
        (Ins::I64ShrS, Instruction::I64ShrS),
        (Ins::F32Eq, Instruction::F32Eq),
        (Ins::F32Ne, Instruction::F32Ne),
        (Ins::F32Lt, Instruction::F32Lt),
        (Ins::F32Gt, Instruction::F32Gt),
        (Ins::F32Le, Instruction::F32Le),
        (Ins::F32Ge, Instruction::F32Ge),
        (Ins::F32Add, Instruction::F32Add),
        (Ins::F32Sub, Instruction::F32Sub),
        (Ins::F32Mul, Instruction::F32Mul),
        (Ins::F32Div, Instruction::F32Div),
        (Ins::F32Neg, Instruction::F32Neg),
        (Ins::F64Eq, Instruction::F64Eq),
        (Ins::F64Ne, Instruction::F64Ne),
        (Ins::F64Lt, Instruction::F64Lt),
        (Ins::F64Gt, Instruction::F64Gt),
        (Ins::F64Le, Instruction::F64Le),
        (Ins::F64Ge, Instruction::F64Ge),
        (Ins::F64Add, Instruction::F64Add),
        (Ins::F64Sub, Instruction::F64Sub),
        (Ins::F64Mul, Instruction::F64Mul),
        (Ins::F64Div, Instruction::F64Div),
        (Ins::F64Neg, Instruction::F64Neg),
        (Ins::I32WrapI64, Instruction::I32WrapI64),
        (Ins::I64ExtendI32S, Instruction::I64ExtendI32S),
        (Ins::I32TruncF32S, Instruction::I32TruncF32S),
        (Ins::I32TruncF64S, Instruction::I32TruncF64S),
        (Ins::I64TruncF32S, Instruction::I64TruncF32S),
        (Ins::I64TruncF64S, Instruction::I64TruncF64S),
        (Ins::F32ConvertI32S, Instruction::F32ConvertI32S),
        (Ins::F32ConvertI64S, Instruction::F32ConvertI64S),
        (Ins::F64ConvertI32S, Instruction::F64ConvertI32S),
        (Ins::F64ConvertI64S, Instruction::F64ConvertI64S),
        (Ins::F64PromoteF32, Instruction::F64PromoteF32),
        (Ins::F32DemoteF64, Instruction::F32DemoteF64),
        (Ins::I32ReinterpretF32, Instruction::I32ReinterpretF32),
        (Ins::I64ReinterpretF64, Instruction::I64ReinterpretF64),
    ];
    for (i, (a, b)) in cases.into_iter().enumerate() {
        let x: Vec<u8> = ours(a);
        let y: Vec<u8> = wasm_instr(&b);
        assert_eq!(x, y, "fall {i}");
    }
}

#[test]
fn mini_module_runs_in_node() {
    use compiler::wasmenc::{
        encode_ins, header, put_code_body, put_data_active, put_export_func, put_export_memory,
        put_func_decl, put_func_type, put_global_i32, put_memory, put_name_section, put_section,
        put_uleb, Ins, VAL_I32,
    };
    let mut module: Vec<u8> = header();

    let mut tb: Vec<u8> = Vec::new();
    put_uleb(&mut tb, 1);
    let params: Vec<u8> = Vec::new();
    let mut results: Vec<u8> = Vec::new();
    results.push(VAL_I32);
    put_func_type(&mut tb, &params, &results);
    put_section(&mut module, 1, &tb);

    let mut fb: Vec<u8> = Vec::new();
    put_uleb(&mut fb, 1);
    put_func_decl(&mut fb, 0);
    put_section(&mut module, 3, &fb);

    let mut mb: Vec<u8> = Vec::new();
    put_memory(&mut mb, 1, 1);
    put_section(&mut module, 5, &mb);

    let mut gb: Vec<u8> = Vec::new();
    put_global_i32(&mut gb, true, 1024);
    put_section(&mut module, 6, &gb);

    let mut eb: Vec<u8> = Vec::new();
    put_uleb(&mut eb, 2);
    let e1: String = String::from("answer");
    put_export_func(&mut eb, &e1, 0);
    let e2: String = String::from("memory");
    put_export_memory(&mut eb, &e2, 0);
    put_section(&mut module, 7, &eb);

    let mut cb: Vec<u8> = Vec::new();
    put_uleb(&mut cb, 1);
    let locals: Vec<u8> = Vec::new();
    let mut body: Vec<u8> = Vec::new();
    encode_ins(&mut body, Ins::I32Const(42));
    encode_ins(&mut body, Ins::End);
    put_code_body(&mut cb, &locals, &body);
    put_section(&mut module, 10, &cb);

    let mut db: Vec<u8> = Vec::new();
    let data: Vec<u8> = vec![104, 105];
    put_data_active(&mut db, 1024, &data);
    put_section(&mut module, 11, &db);

    let idx: Vec<u32> = vec![0];
    let names: Vec<String> = vec![String::from("answer")];
    put_name_section(&mut module, &idx, &names);

    let dir = std::env::temp_dir().join("wasmrustwasm_wasmenc");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mini.wasm");
    std::fs::write(&wp, &module).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const v=e.answer();const u=new Uint8Array(e.memory.buffer);\
                  console.log(v+','+u[1024]+','+u[1025]);});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(stdout, "42,104,105", "stderr: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn saturating_trunc_encodings() {
    assert_eq!(
        ours(compiler::wasmenc::Ins::I32TruncSatF32S),
        wasm_instr(&Instruction::I32TruncSatF32S)
    );
    assert_eq!(
        ours(compiler::wasmenc::Ins::I32TruncSatF64S),
        wasm_instr(&Instruction::I32TruncSatF64S)
    );
    assert_eq!(
        ours(compiler::wasmenc::Ins::I64TruncSatF32S),
        wasm_instr(&Instruction::I64TruncSatF32S)
    );
    assert_eq!(
        ours(compiler::wasmenc::Ins::I64TruncSatF64S),
        wasm_instr(&Instruction::I64TruncSatF64S)
    );
}
