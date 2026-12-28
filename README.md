# Rust Drills 🦀

A place to learn Rust concepts and turn that knowledge into practice, one question at a time.

The approach behind this repository is **learn first, practise second**. I am studying Rust topic by topic, then solving the questions from the PDF in this repository. The aim is not just to get a program working, but to understand the Rust concepts used to build it.

## The question set

All exercises are taken from the question set below:

📄 **[Rust Coding Questions](public/rust_coding_questions.pdf)**

Open the PDF after studying a topic and attempt the questions that use that topic. There is no need to solve the entire question set at once.

## The learning workflow

Repeat this cycle for every Rust topic:

### 1. Learn the concept

- Read the corresponding section of [The Rust Programming Language (The Rust Book)](https://doc.rust-lang.org/book/).
- Understand the idea, syntax, rules, and the problem the feature solves.
- Pay attention to compiler messages and *why* Rust accepts or rejects particular code.

### 2. Experiment with small examples

Before attempting the PDF questions, write a few tiny programs of your own. Change inputs, try edge cases, and deliberately make small mistakes to understand the compiler's feedback.

### 3. Attempt the related questions

- Find questions in the PDF that use the topic you just learned.
- Solve them independently before checking hints or other solutions.
- Start with a straightforward solution; improve it only after it works.
- Do not use concepts you have not studied yet just to make a solution more complicated.

### 4. Verify your solution

Run the program with normal, boundary, and invalid inputs where relevant. Check the output and make sure you can explain each important line of code.

### 5. Review and move on

Write down anything that was confusing, revisit the relevant Rust Book section, and then continue to the next topic. Revisit difficult questions later without looking at your previous solution.

> **The rule:** Learn → Experiment → Attempt → Test → Review. Avoid copying solutions. The goal is to become comfortable solving problems using Rust, not just to complete a checklist.

## Keeping solutions organised

Each question has its own small Cargo project. The directory name follows the question number:

```text
drills/
├── public/
│   └── rust_coding_questions.pdf
├── q1/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── src/
│       └── main.rs
├── q2/
│   └── ...
├── q3/
│   └── ...
└── README.md
```

Create a new project from the repository root for the next question:

```bash
cargo new q2
```

Replace `q2` with the relevant question number as you continue. To run a solution:

```bash
cd q2
cargo run
```

To check it without running:

```bash
cargo check
```

The root `.gitignore` ignores Rust `target/` build directories throughout the repository, so build artefacts from each Cargo project do not need to be committed.

## Useful resources

- [The Rust Programming Language — The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [Cargo documentation](https://doc.rust-lang.org/cargo/)

## Progress

This repository grows as I learn. Each folder represents a question I have attempted, and the solutions are a record of my progress with Rust.

**Understand the concept. Write the code yourself. Learn from the compiler. Repeat.** 🦀
