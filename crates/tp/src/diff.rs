//! What a recovered source changes, as `patch -p1` and `git apply` read it.

const AROUND: usize = 3;

/// One hunk from the first change to the last. Empty when nothing changed.
pub fn unified(path: &str, old: Option<&str>, new: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.unwrap_or("").split_inclusive('\n').collect(), new.split_inclusive('\n').collect());
    if a == b {
        return String::new();
    }
    let first = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let last = a[first..].iter().rev().zip(b[first..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (was, is) = (&a[first..a.len() - last], &b[first..b.len() - last]);

    // The longest run of lines both have, counted from the end.
    let mut same = vec![vec![0_u32; is.len() + 1]; was.len() + 1];
    for i in (0..was.len()).rev() {
        for j in (0..is.len()).rev() {
            same[i][j] = if was[i] == is[j] { same[i + 1][j + 1] + 1 } else { same[i + 1][j].max(same[i][j + 1]) };
        }
    }
    let before = first.min(AROUND);
    let after = last.min(AROUND);
    let mut lines: Vec<(char, &str)> = a[first - before..first].iter().map(|l| (' ', *l)).collect();
    let (mut i, mut j) = (0, 0);
    while i < was.len() || j < is.len() {
        if i < was.len() && j < is.len() && was[i] == is[j] {
            lines.push((' ', was[i]));
            (i, j) = (i + 1, j + 1);
        } else if i < was.len() && (j == is.len() || same[i + 1][j] >= same[i][j + 1]) {
            lines.push(('-', was[i]));
            i += 1;
        } else {
            lines.push(('+', is[j]));
            j += 1;
        }
    }
    lines.extend(a[a.len() - last..][..after].iter().map(|l| (' ', *l)));

    let range = |all: usize, len: usize| if len == 0 { format!("{},0", all.min(first - before)) } else { format!("{},{len}", first - before + 1) };
    let from = if old.is_some() { format!("a/{path}") } else { "/dev/null".into() };
    let mut out = format!("--- {from}\n+++ b/{path}\n@@ -{} +{} @@\n", range(a.len(), before + was.len() + after), range(b.len(), before + is.len() + after));
    for (mark, line) in lines {
        out.push(mark);
        out.push_str(line);
        if !line.ends_with('\n') {
            out.push_str("\n\\ No newline at end of file\n");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::unified;

    #[test]
    fn a_change_is_one_hunk_with_three_lines_around_it() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
        assert_eq!(unified("x", Some(old), old), "");
        assert_eq!(unified("x", Some(old), &old.replace("5\n", "five\nand\n")), "--- a/x\n+++ b/x\n@@ -2,7 +2,8 @@\n 2\n 3\n 4\n-5\n+five\n+and\n 6\n 7\n 8\n");
        assert_eq!(unified("x", None, "a\nb"), "--- /dev/null\n+++ b/x\n@@ -0,0 +1,2 @@\n+a\n+b\n\\ No newline at end of file\n");
    }
}
