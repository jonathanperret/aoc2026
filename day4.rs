use std::fs::read_to_string;

fn main() {
    let sample: Vec<_> = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
    .lines()
    .collect();
    println!("sample={:?}", part1(&sample));

    let content = read_to_string("day4.txt").unwrap();

    let barcodes: Vec<_> = content.lines().collect();
    println!("part1={:?}", part1(&barcodes));

    let barcode = barcodes.concat();
    println!("part2={:?}", optimize(&barcode));
}

fn part1(barcodes: &Vec<&str>) -> usize {
    barcodes.iter().map(|barcode| optimize(barcode)).sum()
}

fn optimize(barcode: &str) -> usize {
    let barcode_chars: Vec<_> = barcode.chars().collect();
    for len in 1..barcode_chars.len() + 1 {
        let mut pattern = Vec::<char>::new();
        let mut success = true;
        for chunk_index in 0..((barcode_chars.len() + len - 1) / len) {
            let chunk = &barcode_chars
                [chunk_index * len..(chunk_index * len + len).min(barcode_chars.len())];
            let mut new_pat = Vec::<char>::new();
            for j in 0..len {
                let &chunk_c = chunk.get(j).unwrap_or(&'?');
                let &pat_c = pattern.get(j).unwrap_or(&'?');
                if pat_c == '?' || pat_c == chunk_c {
                    new_pat.push(chunk_c);
                } else if chunk_c == '?' {
                    new_pat.push(pat_c);
                } else {
                    success = false;
                    break;
                }
            }
            if !success {
                break;
            }
            pattern = new_pat;
        }
        if success {
            return len;
        }
    }
    panic!("oops {:?}", barcode);
}
