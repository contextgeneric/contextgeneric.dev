// Replaces a blog post's `<!--truncate-->` marker with the newsletter's subscribe panel.
//
// The plugin adds the panel to a post's page and leaves the list view's excerpt without one. The
// blog compiles each post twice through the same rehype plugins, with the same `file.path`: once
// as the page, which holds the marker as a root-level comment node, and once as the excerpt, cut
// before the marker. The excerpt therefore lacks the marker while its source file holds one. A
// post without a marker shows whole in the list, so it gets the panel at its end in both.
//
// The blog's `feedOptions.createFeedItems` removes the panel from the feeds by its opening tag, so
// change that pattern with the tag.

import fs from 'node:fs';

const MARKER = /^\s*truncate\s*$/;
const SOURCE_MARKER = /<!--\s*truncate\s*-->/;
const SUBSCRIBE = 'https://contextgeneric.substack.com/subscribe';

export default function rehypeSubscribeBox() {
  return (tree, file) => {
    const box = subscribeBox(file.data?.frontMatter?.substack);
    const i = tree.children.findIndex(
      (node) => node.type === 'comment' && MARKER.test(node.value),
    );
    if (i >= 0) {
      tree.children.splice(i, 1, box);
    } else if (!SOURCE_MARKER.test(fs.readFileSync(file.path, 'utf8'))) {
      tree.children.push(box);
    }
  };
}

function el(tagName, properties, children = []) {
  return {type: 'element', tagName, properties, children};
}

function text(value) {
  return {type: 'text', value};
}

// Builds the subscribe panel: a heading, and a form whose email field and button share one
// control, like Substack's own widget. The form opens Substack's subscribe page in a new tab, which
// fills its email field from `?email=`, and the reader confirms there beside Substack's terms. No
// request reaches Substack before a reader submits. The footer's Newsletter column in
// `docusaurus.config.ts` repeats the form, so change both copies together.
function subscribeBox(substack) {
  const children = [
    el('div', {className: ['cgp-subscribe__text']}, [
      el('p', {className: ['cgp-subscribe__title']}, [text('Get new CGP posts by email')]),
      el('p', {className: ['cgp-subscribe__note']}, [text('A free newsletter on Substack.')]),
    ]),
    el(
      'form',
      {
        className: ['cgp-subscribe__form'],
        action: SUBSCRIBE,
        method: 'get',
        target: '_blank',
        rel: ['noopener'],
      },
      [
        el('input', {
          className: ['cgp-subscribe__email'],
          type: 'email',
          name: 'email',
          autoComplete: 'email',
          required: true,
          placeholder: 'Your email',
          ariaLabel: 'Email address for the Context-Generic Programming newsletter',
        }),
        el('button', {className: ['cgp-subscribe__button'], type: 'submit'}, [text('Subscribe')]),
      ],
    ),
  ];
  if (substack) {
    children.push(
      el('p', {className: ['cgp-subscribe__copy']}, [
        text('This post is also '),
        el('a', {href: substack}, [text('on Substack')]),
        text(', where you can comment on it and share it.'),
      ]),
    );
  }
  // The inner element holds the grid, because the panel is the container that its width query
  // reads. The label names the panel among the page's other asides, such as the blog's sidebar.
  return el('aside', {className: ['cgp-subscribe'], ariaLabel: 'Newsletter'}, [
    el('div', {className: ['cgp-subscribe__inner']}, children),
  ]);
}
