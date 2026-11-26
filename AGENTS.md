# Working on coreg-rs

## Collaboration

Design before implementation. Work through the existing Python implementation and the Rust design together, one component at a time. Explain the science, requirements, and design choices so Casey can build his understanding and participate in decisions. Do not implement a component until Casey asks for it or explicitly delegates it. He may choose to delegate more implementation later.

Small examples can be useful for teaching or as steps toward the complete implementation. Identify their purpose and limitations, and discuss how they connect to the full requirements.

## Performance and dependencies

Design for both speed and accuracy from the outset. Establish the relevant input sizes, numeric precision, target hardware, runtime requirements, and accuracy requirements before choosing an implementation. Verify correctness and measure performance against those requirements.

Evaluate dependencies individually with Casey. Identify the capabilities the project needs, what each dependency provides, the size and implications of its dependency graph, the effort and maintenance involved in a custom implementation, and how to verify correctness and speed. Consider focused dependencies and custom implementations based on the actual requirements.
