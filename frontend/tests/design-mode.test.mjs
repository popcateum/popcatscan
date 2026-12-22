import assert from 'node:assert/strict';
import test from 'node:test';
import { variables } from '../src/env.ts';

const design = variables.DESIGN_MODE;

test('the server and browser share the design selected at startup', () => {
  assert.equal(design.public, true);
  assert.notEqual(design.static, true);
  for (const value of ['popcateum', '  Popcateum  ']) {
    assert.deepEqual(design.schema['~standard'].validate(value), { value: 'popcateum' });
  }
});

test('only known design names reach the HTML attribute', () => {
  for (const value of [undefined, '', 'classic', 'unknown', 'popcateum" lang="ko']) {
    assert.deepEqual(design.schema['~standard'].validate(value), { value: 'classic' });
  }
});
