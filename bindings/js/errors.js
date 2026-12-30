/** The file is not a replay, or it is damaged. */
export class ReplayError extends Error {
  name = "ReplayError";
}

/** WebAssembly stopped in the middle of something. */
export class Crash extends ReplayError {
  constructor(cause) {
    super("the parser failed on damaged data", { cause });
  }
}
