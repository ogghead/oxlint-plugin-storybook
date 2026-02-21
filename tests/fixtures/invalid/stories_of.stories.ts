// Uses deprecated storiesOf API - should trigger no-stories-of rule
import { storiesOf } from '@storybook/react';

storiesOf('Components/Button', module)
  .add('Primary', () => '<button>Click me</button>');
