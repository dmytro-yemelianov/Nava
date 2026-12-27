// The host's time as the engine reads it: seconds since 1970 of the zone the
// session started in. The offset is read once, when the clock starts, so a
// zone that changes during a game does not move the time played (C counts it
// with time()).
let offset = 0;

export function readZone() {
  offset = -new Date().getTimezoneOffset() * 60;
}

// The zone's offset the clock started with, in seconds: the extended log's times are UTC.
export const zoneOffset = () => offset;

export const hostNow = () => Math.floor(Date.now() / 1000) + offset;
