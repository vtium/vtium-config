//! A helper replaced between groups of 256 files. Each greeting names
//! its revision and each NotAFont reply names the same revision in words.

use std::path::Path;

pub fn helper(program: &Path, revisions: &[u8]) {
    let mut script = String::from(
        "#!/bin/sh\nn=0\nif test -f \"$0.count\"; then read -r n < \"$0.count\"; fi\nn=$((n+1))\necho \"$n\" > \"$0.count\"\ncase $n in\n",
    );
    for (i, rev) in revisions.iter().enumerate() {
        let start = i + 1;
        if *rev == 0 {
            script.push_str(&format!("{start}) exec sleep 30;;\n"));
            continue;
        }
        script.push_str(&format!("{start}) cat \"$0.{start}\";;\n"));
        let mut bytes = vec![
            23,
            0,
            0,
            0,
            9,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            *rev,
            0,
            0,
            0,
            b'a' + u8::try_from(i).unwrap(),
        ];
        let word = match rev {
            1 => b"OLD",
            2 => b"NEW",
            _ => b"end",
        };
        for _ in 0..256 {
            bytes.extend_from_slice(&[19, 0, 0, 0, 3, 0, 0, 0]);
            bytes.extend_from_slice(word);
        }
        std::fs::write(program.with_extension(start.to_string()), bytes).expect("the replies");
    }
    script.push_str("*) exit 9;;\nesac\nexec cat >/dev/null\n");
    vtium_testscript::executable(program, &script);
}
