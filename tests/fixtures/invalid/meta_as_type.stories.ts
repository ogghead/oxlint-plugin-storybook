// Invalid: use `satisfies` instead of `as` for the meta type assertion.
type Meta = { component: unknown };

export default { component: 'Button' } as Meta;

export const Primary = {};
