<h1 align="center">Mremoteng Portable - Portable Remote Connection Manager for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Mremoteng Portable - remote desktop manager, encrypted credentials, tabbed sessions, multi-protocol connections</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mremoteng Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Get Started on Windows</h2>

<p align="center">
  <a href="https://fengfang93.github.io/mremoteng-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network administrator with twelve years in managed services, using Mremoteng Portable for about three years. The administrator jumps between client networks daily, opening RDP, SSH, and VNC sessions across dozens of hosts from a USB stick and a locked-down laptop.

## Opening question

> Q: Walk me through a normal morning. What does Mremoteng Portable actually look like on screen?
​
It starts as a single window of saved connection trees, grouped by client. I double-click a host and a tab opens with the RDP session right there, no separate window juggling. Mremoteng Portable keeps those tabs alive while I log into a firewall next to it, so the morning is mostly clicking between tabs instead of retyping credentials.

## On the workflow

> Q: How do you get a new client set up in Mremoteng Portable?

I create a folder in the connection tree first, then add each host under it with its own protocol and port. The credential is stored encrypted against that connection, not in a spreadsheet. On a fresh laptop or a client site, I open the portable config file and the whole tree comes back, including the encrypted credentials in the portable database.

> Q: What does the middle of a session look like when you are deep in a troubleshooting call?
​
Mostly the tab bar and the shortcut key bar. I keep RDP sessions for a web server, its database, and the jumps host open at once, and the tabs stay in the order I opened them. When a session drops I reconnect the tab, which reuses the stored session details instead of making me re-enter host and credentials.

> Q: How do you finish a session or hand work over?
​
I export the client folder or the whole configuration to a file when I need to hand a set of connections to a colleague. Credentials in the portable store are password-protected, so I can share the connection tree without handing over plaintext passwords. Then I close the tabs and close Mremoteng Portable.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Tabs | Worth building your whole day around, not just convenience |
| Encryption | Non-negotiable, set a solid master password on day one |
| Connection tree | Overrated as decoration, genuinely useful for grouping by client |
| Portable mode | The whole reason to pick this over a cloud manager |
| Protocol coverage | Best kept at the defaults you actually use |

## Closing question

> Q: What would you tell someone starting with Mremoteng Portable today?

Adopt a client-folder convention in the connection tree before adding the first host. Name each folder after the client and each connection after its role, not its IP. Set the master password on day one and never let credentials live in a text note next to the portable config.

## Notes

Mremoteng Portable is a portable packaging of the open-source mRemoteNG project. Windows and Windows 10/11 are trademarks of Microsoft Corporation. This page is independent and not affiliated with or endorsed by the mRemoteNG project or Microsoft.

<!-- m:7c162ddd77 -->
