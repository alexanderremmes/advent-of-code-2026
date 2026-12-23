pub fn solve(input: &str) -> (String, String) {
    (task_one(input).to_string(), task_two(input).to_string())
}

fn task_one(input: &str) -> usize {
    let barcodes: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let mut result = 0;
    for barcode in barcodes {
        let unique = barcode
            .iter()
            .filter(|&&c| c != b'?')
            .copied()
            .collect::<std::collections::HashSet<u8>>()
            .len();

        'lengths: for length in unique.max(1)..=barcode.len() {
            let mut sequence = vec![b'?'; length];

            for (idx, c) in barcode.iter().enumerate() {
                if *c == b'?' {
                    continue;
                }

                let position = idx % length;
                if sequence[position] == b'?' {
                    sequence[position] = *c;
                }
                if sequence[position] != *c {
                    continue 'lengths;
                }
            }
            result += length;
            break;
        }
    }

    result
}

fn task_two(input: &str) -> usize {
    let barcode: Vec<u8> = input.replace("\n", "").into_bytes();

    'lengths: for length in 1..=barcode.len() {
        let mut sequence = vec![b'?'; length];

        for (idx, c) in barcode.iter().enumerate() {
            if *c == b'?' {
                continue;
            }

            let position = idx % length;
            if sequence[position] == b'?' {
                sequence[position] = *c;
            }
            if sequence[position] != *c {
                continue 'lengths;
            }
        }
        return length;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const T1_E1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    #[test]
    fn task1_e1() {
        assert_eq!(task_one(T1_E1), 16);
    }

    const T2_E1: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn task1_e2() {
        assert_eq!(task_two(T2_E1), 16);
    }
}
