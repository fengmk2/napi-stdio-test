import test from 'ava'

import { plus100, run } from '../index'

// test('sync function from native code', (t) => {
//   const fixture = 42
//   t.is(plus100(fixture), fixture + 100)
// })

test('run', async (t) => {
  const result = await run(["--version"])
  t.is(result, 0)
})