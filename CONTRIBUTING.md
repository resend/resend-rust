# Contributing

Thank you for considering contributing to the Resend Rust SDK.

## Reporting bugs

Test the latest version first. Then [open an issue](https://github.com/resend/resend-rust/issues/new/choose) with the version, the steps to reproduce the bug, what you expected and what you got.

## Requesting features

Describe your use case in [Discussions](https://github.com/resend/resend-rust/discussions/new?category=ideas) before you write code. Once we agree on the feature and how it should work, you're welcome to open a pull request.

## Opening pull requests

- Bug fixes need an issue, and features need an agreed-upon request. Link it in the pull request.
- Keep the change to one problem, and add tests.
- Say in your own words what the change is for and what it does.

## AI-assisted contributions

You're welcome to use AI tools to explore the codebase, draft changes, and write tests. You are still responsible for everything you submit.

- Don't mass-submit low-quality pull requests. We treat that as spam and may close them and block the account.

Coding agents should read rules from [AGENTS.md](https://github.com/resend/resend-rust/blob/main/AGENTS.md).

## Running the Tests

The tests make calls to the Resend API which means that the `RESEND_API_KEY` must be set in order to
run them. 

You will notice that some of the tests are slow, there's 2 reasons for this:

1. The tests all use a shared client that implements rate-limiting to avoid getting errors from
   the server
2. There are some thread sleep statements here and there to make sure that calls that create a
   resource have been properly processed

Note that because rate limiting only works for the non`blocking` feature, if more non-async tests
are added, it might be necessary to add thread sleeps.

## Missing/New Features

Before implementing or even suggesting a new feature, make sure to check the unreleased section of
[the Changelog](./CHANGELOG.md). The reason for that is that sometimes I might implement something
but not publish it immediately to avoid flooding crates.io with new releases every time a small
change is made. Open an issue about it and I'll be sure to cut a release!
