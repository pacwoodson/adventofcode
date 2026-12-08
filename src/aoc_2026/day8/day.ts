const log = (...a: any[]) => console.log(...a)

const input_test = `
Seed: abcde
Password start: 60
Password length: 8
`.trim()

const input_test_result = "dceacbed"

function parse_input(input: string): [string, number, number] {
  const lines = input.split('\n');
  const seed = lines[0].split(" ").at(-1) || "";
  const start = Number(lines[1].split(" ").at(-1));
  const length = Number(lines[2].split(" ").at(-1));
  return [seed, start, length]
}

function get_password_simple(seed: string, start: number, length: number, offset: number = 0): string {
  let n = 1;
  let extended_seed = seed;
  let real_start = start + offset;
  while (extended_seed.length < (real_start + length)) {
    extended_seed += extended_seed.substring(n-1, n-1 + n).split('').reverse().join('');
    n++;
  }
  return extended_seed.substring(real_start-1, real_start-1+length)
}

function get_password(seed: string, start: number, length: number, offset: number = 0): string {
  let real_start = start + offset;
  let required_end = real_start + length;

  const n_forp = (p: number): number => {
    //   len_1 = seed.length + 1
    //   len_2 = seed.length + 1 + 2
    //   len_n = seed.length + n*(n+1)/2;
    //   required_end <= seed.length + n*(n+1)/2
    //   n*(n+1)/2 + (seed.length - required_end) = 0
    //   n^2 + n + 2*(seed.length - required_end) = 0

    const a = 1;
    const b = 1;
    const c = 2*(seed.length - p);
    const d = b * b - 4 * a * c
    let expected_n
    if (d < 0) throw new Error('no sol')
    if (d === 0) {
      expected_n = -b / (2 * a)
    } else {
      let expected_n_1 = (-b-Math.sqrt(d))/(2*a)
      let expected_n_2 = (-b + Math.sqrt(d)) / (2 * a)
      expected_n = Math.ceil(Math.max(expected_n_1, expected_n_2))
    }
    return expected_n
  }

  // const expected_n = n_forp(required_end - 1)
  // log("expected_n", expected_n)

  const charAt = (p: number): string => {
    if (p <= seed.length) return seed.at(p - 1)!
    else {
      const n = n_forp(p);
      const len_before_p = ((n-1)*n) / 2
      const p_n_start = seed.length + len_before_p
      const p_off = p - p_n_start
      const prev_pos = 2*n - p_off
      // log(p, n, len_before_p, p_n_start, p_off, prev_pos)

      const char_prev = charAt(prev_pos)
      return char_prev
    }
  }

  let password = ""
  for (let i = real_start; i < required_end; i++) {
    password += charAt(i)
  }
  return password;
}

function solve(input: string, offset: number = 0): string {
  const [seed, start, length] = parse_input(input);
  const password = get_password(seed, start, length, offset);
  // log(password)
  return password
}

function test() {
  if (solve(input_test) === input_test_result) {
    log("TEST ok");
  } else {
    log("TEST not ok")
  }
}

test()

const input = (await Bun.file('./input').text()).trim();
log("output", solve(input))
log("output", solve(input, 100000000000000))
