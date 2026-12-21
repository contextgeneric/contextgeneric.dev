// Replaces a blog post's `<!--truncate-->` marker with a box that offers the newsletter and the
// feed.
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
const EMBED = 'https://contextgeneric.substack.com/embed?transparent=1';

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

// The frame cannot follow the site's theme switch, so the box holds one form per theme, and
// `custom.css` hides the other. A hidden frame with `loading="lazy"` is never requested.
function form(theme, src) {
  return el('iframe', {
    className: ['cgp-subscribe-frame', `cgp-subscribe-frame--${theme}`],
    src,
    title: 'Subscribe to Context-Generic Programming by email',
    loading: 'lazy',
  });
}

function subscribeBox(substack) {
  const children = [
    el('p', {className: ['cgp-subscribe__caption']}, [
      text('Subscribe for free to get new posts on Context-Generic Programming (CGP) by email.'),
    ]),
    form('light', EMBED),
    form('dark', `${EMBED}&light=1`),
    // The feed is a file rather than a route, so `pathname://` keeps it out of the broken-link
    // check, and `_self` keeps it in the reader's tab.
    el('p', {}, [
      text('You can also follow the blog in a feed reader through its '),
      el('a', {href: 'pathname:///blog/atom.xml', target: '_self'}, [text('RSS/Atom feed')]),
      text('.'),
    ]),
  ];
  if (substack) {
    children.push(
      el('p', {}, [
        text('This post is also '),
        el('a', {href: substack}, [text('on Substack')]),
        text(', where you can comment on it and share it.'),
      ]),
    );
  }
  return el('aside', {className: ['cgp-subscribe']}, children);
}
