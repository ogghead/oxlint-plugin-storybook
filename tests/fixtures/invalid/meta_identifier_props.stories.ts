// Invalid: meta properties `title` and `args` should be inline, not variable references.
const myTitle = 'Components/Button';

export default {
  title: myTitle,
  component: 'Button',
};

export const Primary = {};
