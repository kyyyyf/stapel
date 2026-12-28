// The eight open choices of hidden-tests.spec.ts, printed and not judged. Run in the judge of S and of P.
import { IsAlphanumeric, IsDefined, IsOptional, IsString, ValidateIf, ValidateNested, ValidatePromise } from '../../src/decorator/decorators';
import { Validator } from '../../src/validation/Validator';

class Bar {
  @IsAlphanumeric()
  baz = 'a';
}
const each = { each: true };
class C1 { @IsOptional(each) @IsString(each) x: any; }
class C2 { @IsOptional(each) @ValidateNested(each) x: any; }
class C3 { @IsOptional(each) @ValidateNested() x: any; }
class C4 { @ValidateIf((_o, v) => v !== null, each) @ValidateNested(each) x: any; }
class C5 { @IsDefined(each) @IsOptional(each) @ValidateNested(each) x: any; }
class C6 { @ValidateNested(each) x: any; }
class C7 { @IsOptional(each) @ValidatePromise() @ValidateNested(each) x: any; }
class C8 { @IsOptional({ each: true, validateIf: () => false }) @ValidateNested(each) x: any; }

const flat = (errors: any[]): any => errors.map(e => [e.property, e.constraints, flat(e.children || [])]);

it('prints the open choices', async () => {
  const b = new Bar();
  const cases: [string, any, any][] = [
    ['1 other validator', C1, ['a', null]],
    ['2 inner array', C2, [[b, null], [null]]],
    ['3 no each on ValidateNested', C3, [b, null]],
    ['4 ValidateIf with each', C4, [b, null]],
    ['5 IsDefined beside IsOptional', C5, [b, null]],
    ['6 undefined without IsOptional', C6, [b, undefined]],
    ['7 promise of an array', C7, Promise.resolve([b, null])],
    ['8 validateIf on IsOptional', C8, [b, null]],
  ];
  const lines: string[] = [];
  for (const [name, type, value] of cases) {
    const object = new type();
    object.x = value;
    lines.push(`${name}: ${JSON.stringify(flat(await new Validator().validate(object)))}`);
  }
  process.stdout.write(lines.map(l => `CHOICE ${l}\n`).join(''));
});
