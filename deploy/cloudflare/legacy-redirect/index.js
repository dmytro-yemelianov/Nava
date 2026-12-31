// Permanent redirect from the old names of the game, NetRust and NetHackED, to Nava, keeping path and query.
export default {
  fetch(request) {
    const url = new URL(request.url);
    url.hostname = 'nava.yemelianov.dev';
    return Response.redirect(url.toString(), 301);
  },
};
