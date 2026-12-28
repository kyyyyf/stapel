import { ArrayMinSize, IsAlphanumeric, IsOptional, ValidateNested } from '../../src/decorator/decorators';
import { validate, validateSync } from '../../src/index';

/*
 * Open choices: the issue and the README do not decide them, so no test here covers them.
 *
 * 1. Null elements for value validators, such as `@IsOptional({ each: true }) @IsString({ each: true })`:
 *    the issue speaks only of ValidateNested.
 * 2. Null elements deeper in a multi-dimensional array: neither text says how deep `each` of IsOptional reaches.
 * 3. `@IsOptional({ each: true })` next to `@ValidateNested()` without `each`: no text describes the mix.
 * 4. `@ValidateIf(condition, { each: true })`: the issue speaks only of IsOptional.
 * 5. `@IsDefined({ each: true })` next to `@IsOptional({ each: true })`: the two contradict each other.
 * 6. An undefined element without IsOptional: no text says whether it is an error.
 * 7. A promise of a collection with null elements: the issue does not mention promises.
 * 8. The option `validateIf` on IsOptional itself: the README describes it only for validators.
 */
describe('IsOptional with each and ValidateNested', () => {
  class Bar {
    @IsAlphanumeric()
    baz: string;
  }

  class Foo {
    @IsOptional({ each: true })
    @ValidateNested({ each: true })
    bars: Map<string, Bar | null> | null;

    @IsOptional({ each: true })
    @ValidateNested({ each: true })
    abc: (Bar | null)[];
  }

  const createBar = (baz: string): Bar => Object.assign(new Bar(), { baz });
  const createFoo = (values: Partial<Foo>): Foo => Object.assign(new Foo(), values);

  // Source: issue, the example as written ("I expect these fields to not have any validation errors")
  it('should accept null elements of a map and an array with validate', async () => {
    const bar1 = createBar('Hello');
    const bar2 = createBar('World');
    const foo = createFoo({
      bars: new Map([
        ['a', bar1],
        ['b', bar2],
        ['c', null],
      ]),
      abc: [bar1, bar2, null],
    });

    expect(await validate(foo)).toEqual([]);
  });

  // Source: issue, the map; README ("It has the same arguments as `validate` method")
  it('should accept a null element of a map with validateSync', () => {
    expect(validateSync(createFoo({ bars: new Map([['c', null]]) }))).toEqual([]);
  });

  // Source: issue, the array; README ("It has the same arguments as `validate` method")
  it('should accept a null element of an array with validateSync', () => {
    expect(validateSync(createFoo({ abc: [createBar('Hello'), null] }))).toEqual([]);
  });

  // Source: issue, the title; README ("perform validation of each item in the set")
  it('should accept a null element of a set', async () => {
    class SetHolder {
      @IsOptional({ each: true })
      @ValidateNested({ each: true })
      bars: Set<Bar | null>;
    }
    const model = Object.assign(new SetHolder(), { bars: new Set([createBar('Hello'), null]) });

    expect(await validate(model)).toEqual([]);
  });

  // Source: issue, the array; the README gives the order of decorators no meaning
  it('should accept a null element when IsOptional stands below ValidateNested', async () => {
    class Reversed {
      @ValidateNested({ each: true })
      @IsOptional({ each: true })
      abc: (Bar | null)[];
    }

    expect(await validate(Object.assign(new Reversed(), { abc: [null] }))).toEqual([]);
  });

  // Source: issue; README ("decorators will be applied on it from both its own class and the base class")
  it('should accept a null element when IsOptional is inherited from the base class', async () => {
    class Base {
      @IsOptional({ each: true })
      abc: (Bar | null)[];
    }
    class Derived extends Base {
      @ValidateNested({ each: true })
      abc: (Bar | null)[];
    }

    expect(await validate(Object.assign(new Derived(), { abc: [null] }))).toEqual([]);
  });

  // Source: issue (null is no error); regression (the invalid element keeps its own index)
  it('should report only the invalid elements of an array, each with its own index', async () => {
    const foo = createFoo({ abc: [null, createBar('not valid!'), null, createBar('Hello'), createBar('?')] });
    const errors = await validate(foo);

    expect(errors.map(error => error.property)).toEqual(['abc']);
    expect(errors[0].constraints).toBeUndefined();
    expect(errors[0].children.map(child => child.property)).toEqual(['1', '4']);
    expect(errors[0].children[0].children[0].property).toEqual('baz');
    expect(errors[0].children[0].children[0].constraints).toHaveProperty('isAlphanumeric');
  });

  // Source: issue (null is no error); regression (the invalid element keeps its own key)
  it('should report only the invalid element of a map, with its key', () => {
    const bars = new Map([
      ['a', null],
      ['b', createBar('not valid!')],
    ]);
    const errors = validateSync(createFoo({ bars }));

    expect(errors.map(error => error.property)).toEqual(['bars']);
    expect(errors[0].children.map(child => child.property)).toEqual(['b']);
    expect(errors[0].children[0].children[0].property).toEqual('baz');
  });

  // Source: README ("Checks if given value is empty (=== null, === undefined)"); regression
  it('should still report elements that are neither an object nor null', async () => {
    const errors = await validate(createFoo({ abc: ['text', 0, '', false] as any }));

    expect(errors).toHaveLength(1);
    expect(errors[0].children.map(child => child.property)).toEqual(['0', '1', '2', '3']);
    expect(errors[0].children[0].constraints).toHaveProperty('nestedValidation');
  });

  // Source: README ("=== null, === undefined"); regression
  it('should accept an undefined element', async () => {
    expect(await validate(createFoo({ abc: [createBar('Hello'), undefined] }))).toEqual([]);
  });

  // Source: issue (the type `Map<string, Bar | null> | null`); regression
  it('should accept null and undefined for the whole property', async () => {
    expect(await validate(createFoo({ bars: null, abc: null }))).toEqual([]);
    expect(await validate(createFoo({ bars: undefined, abc: undefined }))).toEqual([]);
  });

  // Source: regression (null elements stay in the array and count for a validator of the whole array)
  it('should still run a validator of the whole array that has a null element', async () => {
    class Sized {
      @IsOptional({ each: true })
      @ArrayMinSize(2)
      @ValidateNested({ each: true })
      abc: (Bar | null)[];
    }

    const errors = await validate(Object.assign(new Sized(), { abc: [null] }));
    expect(errors).toHaveLength(1);
    expect(errors[0].constraints).toHaveProperty('arrayMinSize');
  });

  // Source: regression; the README gives `each: true` as the way to reach the items
  it('should still report a null element when IsOptional has no each', async () => {
    class Plain {
      @IsOptional()
      @ValidateNested({ each: true })
      abc: (Bar | null)[] | null;
    }

    expect(await validate(Object.assign(new Plain(), { abc: null }))).toEqual([]);
    const errors = await validate(Object.assign(new Plain(), { abc: [createBar('Hello'), null] }));
    expect(errors).toHaveLength(1);
    expect(errors[0].children.map(child => child.property)).toEqual(['1']);
    expect(errors[0].children[0].constraints).toHaveProperty('nestedValidation');
  });

  // Source: regression (IsOptional of one field has no effect on another field)
  it('should still report a null element of a field without IsOptional', async () => {
    class Mixed extends Foo {
      @ValidateNested({ each: true })
      strict: (Bar | null)[];
    }
    const errors = await validate(Object.assign(new Mixed(), { strict: [null] }));

    expect(errors.map(error => error.property)).toEqual(['strict']);
    expect(errors[0].children[0].constraints).toHaveProperty('nestedValidation');
  });

  // Source: issue; README, "Validation groups"; the second half is regression
  it('should accept a null element only in the groups of IsOptional', async () => {
    class Grouped {
      @IsOptional({ each: true, groups: ['lenient'] })
      @ValidateNested({ each: true, groups: ['lenient', 'strict'] })
      abc: (Bar | null)[];
    }
    const model = Object.assign(new Grouped(), { abc: [null] });

    expect(await validate(model, { groups: ['lenient'] })).toEqual([]);
    expect(await validate(model, { groups: ['strict'] })).toHaveLength(1);
  });
});
