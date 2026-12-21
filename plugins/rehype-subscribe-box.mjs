// Replaces a blog post's `<!--truncate-->` marker with a box that offers the newsletter.
//
// The blog compiles each post twice through the same rehype plugins: once as the post's page, and
// once as the list view's excerpt, cut before the marker, with the same `file.path`. The page
// holds the marker as a root-level comment node, which the box replaces. The excerpt lacks the
// marker while its source file holds one, so it stays without a box. A post without a marker
// shows whole in the list, so it gets the box at its end in both compilations.
//
// The blog's `feedOptions.createFeedItems` removes the box from the feeds, so keep its opening
// tag in step with the pattern there.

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

// A panel with a heading and a one-row form: an email field and a button joined in one control,
// like Substack's own widget. The form opens Substack's subscribe page in a new tab, where Substack
// fills its email field from `?email=` and the reader confirms beside Substack's terms. The page
// requests nothing from Substack until a reader submits. The footer's Newsletter column in
// `docusaurus.config.ts` repeats the form, so keep the two in step.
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
  // The inner element holds the grid, because the panel is the container its width query reads.
  // The label names the panel among the page's other asides, such as the blog's sidebar.
  return el('aside', {className: ['cgp-subscribe'], ariaLabel: 'Newsletter'}, [
    el('div', {className: ['cgp-subscribe__inner']}, children),
  ]);
}
