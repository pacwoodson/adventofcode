const log = (...a: any[]) => console.log(...a)

const input_test = `A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B`

const input_test_result = "10185,13797"

type Coords = {
  x: number;
  y: number;
}
type PositionHint = {
  id: string;
} & (
  {
    type: "AT";
    coords: Coords,
  }
  |
  {
    type: "FROM";
    from: string;
    diff: Coords,
  }
  |
  {
    type: "BETWEEN";
    a: string;
    b: string;
  }
)

type Positions = Map<string, Coords>;

function dig(hints_map: Map<string, PositionHint>, id: string, avoid?: string): Coords {
  // log(`dig ${id}`);
  let hint = hints_map.get(id);
  // log(hint)
  if (!hint) {
    log(`no hint: ${id}`);
    //
    // for (let [_, hint_o] of hints_map) {
    //   // if (hint_o.type == "FROM" && hint_o.from == id) {
    //   //   log(`found related hint FROM: ${JSON.stringify(hint_o)}`);
    //   //   log(`ddd ${hint_o.id}`);
    //   //   let o = dig(hints_map, hint_o.id)
    //   //   return {
    //   //     x: o.x - hint_o.diff.x,
    //   //     y: o.y - hint_o.diff.y,
    //   //   }
    //   // }
    //   if (hint_o.type == "BETWEEN" && (hint_o.a == id || hint_o.b == id)) {
    //     log(`found related hint BETWEEN: ${JSON.stringify(hint_o)}`);
    //     let o_a = dig(hints_map, hint_o.id, id)
    //     // let o_b = dig(hints_map, hint_o.b)
    //     return {
    //       x: 0,
    //       y: 0,
    //     }
    //   }
    // }
    throw new Error('not found')
  }

  if (hint.type == "AT") {
    return hint.coords;
  } else if (hint.type == "BETWEEN") {
    const point_a = dig(hints_map, hint.a, avoid);
    const point_b = dig(hints_map, hint.b, avoid);
    return {
        x: (point_b.x + point_a.x)/2,
        y: (point_b.y + point_a.y)/2,
      } as Coords
  } else if (hint.type == "FROM") {
    const point_other = dig(hints_map, hint.from, avoid);
    return {
        x: (point_other.x + hint.diff.x),
        y: (point_other.y + hint.diff.y),
      } as Coords
  } else {
    throw new Error('unknown hint')
  }
}
function find(hints_map: Map<string, PositionHint>, id: string): Coords {
  return dig(hints_map, id)
}

function parse_input(rows: string[]): Map<string, PositionHint> {

  let hints_map: Map<string, PositionHint> = new Map();

  for (let row of rows) {
    // log(row)
    const rs = row.split(" ");
    const id = rs[0];
    if (rs[2] == "at") {
      const coords = rs[3].split(",")
      hints_map.set(id, {
        id,
        type: "AT",
        coords: {
          x: Number(coords[0]),
          y: Number(coords[1]),
        }
      })
    }
    else if (rs[2] == "between") {
      hints_map.set(id, {
        id,
        type: "BETWEEN",
        a: rs[3],
        b: rs[5],
      })
    }
    else {
      const c = rs[2].split(",");
      hints_map.set(id, {
        id,
        type: "FROM",
        from: rs[4],
        diff: {
          x: Number(c[0]),
          y: Number(c[1]),
        }
      })
    }
  }
  // log(hints_map)
  return hints_map;
}

function solve(input: string, from: string): string {
  const rows = input.split("\n");

  const hints_map = parse_input(rows);
  const found_pos = find(hints_map,from);
  // log(found_pos)
  return `${found_pos.x},${found_pos.y}`
}

function test() {
  if (solve(input_test, "SHOVEL") === input_test_result) {
    log("TEST ok");
  } else {
    log("TEST not ok")
  }
}

test()

const input = (await Bun.file('./input').text()).trim();
log("output for SHOVEL", solve(input, "SHOVEL"))
log("output for X", solve(input, "X"))
