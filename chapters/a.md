# Appendix. Finding and identifying the source code

## FTP as historical distribution

The 1992 edition describes an era when source archives were commonly retrieved by anonymous FTP. Treat that information as provenance, not as a recommendation to use legacy servers today. A historical archive name may help identify a version but does not authenticate the contents of an arbitrary mirror.

## Available implementations and documentation

The [author's PAIP repository](https://github.com/norvig/paip-lisp) now provides the book and Lisp code under the repository's [MIT license](https://github.com/norvig/paip-lisp#license). Use the upstream tree and its documentation to identify files, and distinguish its corrections or portability changes from the 1992 printed presentation. This companion's original Python and Rust examples are separate from the author's implementation.

## Worked example

When a chapter example behaves differently from its printed description, record the upstream commit and Lisp implementation, check the author's errata, then make a minimal test that displays both outcomes. This tells another reader exactly what was compared without assuming the two versions are identical.

## Review Q&A

**Is the current repository a frozen copy of the first printing?** No. It is an author-maintained distribution; check commit history and errata before attributing a difference to the original text.
