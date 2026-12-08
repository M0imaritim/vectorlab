# VectorLab

## Mathematics, Rust Engineering, and Post-Quantum Cryptography Curriculum

**Repository:** `vectorlab`\
**Identity:** Personal research and engineering portfolio\
**Visibility:** Public\
**Learning mode:** Build-first, mathematically rigorous\
**Baseline commitment:** Approximately 2 hours per day, 6 days per week\
**Initial duration:** 36 weeks, mastery-paced rather than
deadline-driven\
**Primary language:** Rust (Edition 2024, stable toolchain)

------------------------------------------------------------------------

## 1. Purpose and project identity

VectorLab is a long-term personal research and engineering project for
developing a rigorous understanding of the mathematics behind modern
cryptography, implementing mathematical tools in Rust, studying
lattice-based post-quantum cryptography (PQC), and learning how to
engineer, evaluate, and integrate cryptographic systems responsibly.

The project has three connected outcomes:

1.  **Engineering competence:** implement well-tested mathematical
    primitives and experiments in Rust.
2.  **Research competence:** read papers and standards, reproduce
    selected results, evaluate assumptions, and communicate limitations.
3.  **Practical competence:** understand standards-based PQC
    integration, migration, interoperability, performance, and
    operational security.

The curriculum is deliberately build-first, but it is not code-first at
the expense of mathematics. Each major implementation must be supported
by derivations, tests, and an explanation of why it works.

### What VectorLab is not

-   It is not an attempt to invent a production cryptographic algorithm.
-   It is not a claim that a Rust implementation is secure merely
    because Rust provides memory-safety guarantees.
-   It is not a replacement for peer review, cryptographic audits,
    side-channel analysis, or standards conformance testing.
-   Educational implementations in this repository must never be
    presented as production-ready cryptography.

**Safety rule:** use established, maintained implementations for real
cryptographic operations. Any hand-written cryptographic construction in
VectorLab is for learning, experimentation, or explicitly labelled
research only.

------------------------------------------------------------------------

## 2. Learning outcomes

By the end of the initial programme, you should be able to:

### Mathematics

-   Work confidently with vectors, matrices, linear maps, vector spaces,
    bases, dimension, norms, and inner products.
-   Derive and implement core number-theoretic algorithms.
-   Understand modular arithmetic, finite fields, polynomial rings, and
    quotient rings.
-   Explain lattice bases, determinants, Gram--Schmidt
    orthogonalisation, and the geometric meaning of lattice problems.
-   Explain the Learning With Errors (LWE) problem and how its algebraic
    variants relate to lattice-based cryptography.

### Rust and software engineering

-   Design reusable Rust crates with clear APIs, error handling,
    documentation, and tests.
-   Use traits, generics, iterators, ownership, borrowing, and const
    generics appropriately.
-   Write property-based and differential tests for mathematical code.
-   Benchmark implementations and interpret results without confusing
    speed with security.
-   Keep experiments separate from reusable library code.

### Cryptography and research

-   Explain the purpose and high-level operation of ML-KEM, ML-DSA, and
    SLH-DSA.
-   Read standards and research papers critically.
-   Distinguish a security assumption, a reduction, an implementation
    claim, and an empirical observation.
-   Identify common implementation risks, including timing leakage,
    faulty randomness, invalid parameter handling, and unsafe key
    management.
-   Build a standards-based integration prototype and a defensible PQC
    migration assessment.

### Commercial and professional application

-   Explain PQC migration to a technical stakeholder.
-   Inventory cryptographic dependencies and identify where
    quantum-vulnerable public-key algorithms are used.
-   Produce a small technical assessment, benchmark report, or
    integration proof of concept.
-   Present work publicly with reproducible experiments and honest
    security boundaries.

------------------------------------------------------------------------

## 3. Programme rules and working method

### 3.1 Weekly rhythm

Use six study days per week. The seventh day is for rest or optional
catch-up.

  ------------------------------------------------------------------------
  Activity                                Daily time What to do
  --------------------- ---------------------------- ---------------------
  Mathematics                             35 minutes Read, derive, solve
                                                     problems by hand

  Rust implementation                     60 minutes Implement the day's
                                                     mathematical idea

  Testing and                             15 minutes Test properties, edge
  experiments                                        cases, and examples

  Research notes                          10 minutes Record findings,
                                                     questions, and
                                                     references
  ------------------------------------------------------------------------

The two-hour split is a starting point, not a rigid rule. If a
derivation is not understood, spend more time on the mathematics. If
implementation is straightforward, use the time to test or explain it.

### 3.2 The learning loop

For every important concept:

1.  **Understand:** define it precisely and identify its assumptions.
2.  **Derive:** work through at least one result by hand.
3.  **Implement:** write a small Rust implementation.
4.  **Test:** verify examples, edge cases, and mathematical properties.
5.  **Experiment:** vary inputs and observe behaviour.
6.  **Explain:** write a short explanation in your own words.

Do not move on simply because code compiles. Move on when you can
explain the mathematics, justify the implementation, and test its
important properties.

### 3.3 Required study notes

For every chapter, maintain:

-   `notes.md` --- definitions, explanations, and derivations.
-   `exercises.md` --- worked solutions and unresolved questions.
-   `implementation.md` --- design decisions and code references.
-   `research.md` --- papers, standards, observations, and critiques.

Keep derivations readable. Use LaTeX notation where useful. Record
failed approaches; they are part of the research trail.

### 3.4 Assessment standard

A chapter is complete only when you can:

-   State its key definitions without relying on copied text.
-   Derive its central formulas or algorithms.
-   Implement the relevant computational exercise.
-   Test normal cases, boundary cases, and invalid inputs.
-   Explain limitations and numerical or security caveats.
-   Summarise one useful reference source.

------------------------------------------------------------------------

# Part I --- Mathematical and Computational Foundations

## Chapter 0 --- Rust, tooling, and reproducible mathematical experiments

**Suggested duration:** 1 week

### Objectives

-   Establish a reliable Rust development environment.
-   Understand the repository's crate and experiment boundaries.
-   Learn the testing and documentation workflow.
-   Make experiments reproducible.

### Key concepts

-   Rust ownership, borrowing, references, structs, enums, traits,
    generics, modules.
-   `Result` and error propagation.
-   Unit tests, integration tests, documentation tests.
-   Deterministic test fixtures versus cryptographically secure
    randomness.
-   Reproducible builds and benchmark methodology.

### Mathematical and engineering derivations

There is no major mathematical derivation in this chapter. Instead,
explain the distinction between: - A mathematical function, which maps
inputs to outputs. - A program implementing that function, which also
has types, memory behaviour, errors, and operational constraints. - A
cryptographic implementation, which additionally has security
requirements beyond functional correctness.

### Rust exercises

1.  Create the initial `vectorlab-core` library crate.
2.  Add a small `ArithmeticError` enum and demonstrate idiomatic
    `Result` handling.
3.  Write unit tests and documentation tests.
4.  Add CI that runs formatting, Clippy, tests, and documentation
    builds.
5.  Create an experiment that records its inputs, parameters, and output
    in a reproducible format.

### Research and reading materials

-   The Rust Book: https://doc.rust-lang.org/book/
-   Rust standard library documentation: https://doc.rust-lang.org/std/
-   Cargo Book: https://doc.rust-lang.org/cargo/
-   Rust API Guidelines: https://rust-lang.github.io/api-guidelines/

### Assessment

Produce a working crate with CI. Explain the difference between a test
fixture, a benchmark, and a cryptographic random source.

------------------------------------------------------------------------

## Chapter 1 --- Scalars, vectors, and vector operations

**Suggested duration:** 2 weeks

### Objectives

-   Understand vectors as mathematical objects, not merely arrays.
-   Implement vector operations using Rust const generics.
-   Derive dot products, norms, distances, and orthogonality.
-   Understand where floating-point arithmetic introduces limitations.

### Key concepts

-   Scalars and vector spaces.
-   Vector addition and scalar multiplication.
-   Linear combinations.
-   Dot product / inner product.
-   Euclidean norm and distance.
-   Orthogonality and projection.
-   Floating-point representation and rounding error.

### Mathematical derivations

For vectors (u=(u_1,`\ldots`{=tex},u_n)) and
(v=(v_1,`\ldots`{=tex},v_n)), derive:

**Addition** \[ u+v=(u_1+v_1,`\ldots`{=tex},u_n+v_n) \]

**Scalar multiplication** \[
`\alpha `{=tex}u=(`\alpha `{=tex}u_1,`\ldots`{=tex},`\alpha `{=tex}u_n)
\]

**Dot product** \[ u`\cdot `{=tex}v=`\sum`{=tex}\_{i=1}\^{n}u_iv_i \]

**Euclidean norm** \[ \|u\|\_2=`\sqrt{u\cdot u}`{=tex}
=`\sqrt{\sum_{i=1}^{n}u_i^2}`{=tex} \]

**Distance** \[ d(u,v)=\|u-v\|\_2 \]

**Orthogonality** \[ u`\perp `{=tex}v `\iff `{=tex}u`\cdot `{=tex}v=0 \]

Derive the Cauchy--Schwarz inequality: \[
\|u`\cdot `{=tex}v\|`\leq `{=tex}\|u\|\_2\|v\|\_2 \]

Use the inequality to justify why the normalised dot product lies
between -1 and 1 when both vectors are nonzero.

### Rust exercises

1.  Implement `Vector<const N: usize>` with addition, subtraction,
    scalar multiplication, dot product, norm, and distance.
2.  Implement `is_orthogonal` with a documented tolerance for
    floating-point inputs.
3.  Implement vector normalisation, returning an error for the zero
    vector.
4.  Implement projection of one vector onto another.
5.  Add tests for zero vectors, negative components, large magnitudes,
    and floating-point tolerance.
6.  Add property tests for commutativity of addition, distributivity of
    scalar multiplication, and non-negativity of squared norm.

### Research and reading materials

-   MIT OpenCourseWare, Linear Algebra:
    https://ocw.mit.edu/courses/18-06-linear-algebra-spring-2010/
-   3Blue1Brown, Essence of Linear Algebra:
    https://www.3blue1brown.com/topics/linear-algebra
-   Rust primitive floating-point documentation:
    https://doc.rust-lang.org/std/primitive.f64.html

### Assessment

Given arbitrary small-dimensional vectors, calculate dot products,
norms, distances, and orthogonality by hand and verify them with your
implementation. Explain why exact equality is often inappropriate for
floating-point results.

------------------------------------------------------------------------

## Chapter 2 --- Matrices and linear transformations

**Suggested duration:** 2 weeks

### Objectives

-   Understand matrices as representations of linear transformations.
-   Implement matrix operations.
-   Understand matrix-vector multiplication and composition.
-   Connect matrix structure to solving linear systems.

### Key concepts

-   Matrix dimensions and indexing.
-   Matrix addition and scalar multiplication.
-   Matrix multiplication.
-   Identity and zero matrices.
-   Transpose.
-   Linear transformations.
-   Invertibility and singularity.
-   Systems of linear equations.

### Mathematical derivations

For an (m`\times `{=tex}n) matrix (A) and an (n)-dimensional vector (x),
derive:

\[ (Ax)*i=`\sum`{=tex}*{j=1}\^{n}a\_{ij}x_j \]

For matrices (A) and (B), derive the product: \[
(AB)*{ij}=`\sum`{=tex}*{k=1}\^{n}a\_{ik}b\_{kj} \]

Explain why matrix multiplication is generally not commutative: \[
AB`\ne `{=tex}BA \]

Show that matrix multiplication represents composition of
transformations: \[ A(Bx)=(AB)x \]

### Rust exercises

1.  Implement a generic `Matrix` type with explicit row and column
    dimensions.
2.  Implement transpose, matrix addition, matrix multiplication, and
    matrix-vector multiplication.
3.  Implement identity matrices.
4.  Implement a small Gaussian-elimination solver with pivoting.
5.  Detect singular systems and dimension mismatches using explicit
    errors.
6.  Compare your results against hand-worked examples and a trusted
    numerical library where practical.

### Research and reading materials

-   MIT OCW 18.06 Linear Algebra:
    https://ocw.mit.edu/courses/18-06-linear-algebra-spring-2010/
-   *Introduction to Linear Algebra*, Gilbert Strang.
-   NumPy linear algebra documentation (for comparison and terminology):
    https://numpy.org/doc/stable/reference/routines.linalg.html

### Assessment

Implement a transformation that rotates or reflects a two-dimensional
vector. Demonstrate composition of two transformations and explain why
order matters.

------------------------------------------------------------------------

## Chapter 3 --- Vector spaces, basis, dimension, and orthogonality

**Suggested duration:** 2 weeks

### Objectives

-   Understand vector spaces and subspaces.
-   Determine linear independence, span, basis, and dimension.
-   Understand coordinates relative to a basis.
-   Derive Gram--Schmidt orthogonalisation.

### Key concepts

-   Vector-space axioms.
-   Subspaces.
-   Span and linear combinations.
-   Linear independence and dependence.
-   Basis and dimension.
-   Coordinates and change of basis.
-   Orthogonal and orthonormal bases.
-   Gram--Schmidt process.

### Mathematical derivations

A set of vectors (v_1,`\ldots`{=tex},v_k) is linearly independent if: \[
c_1v_1+`\cdots`{=tex}+c_kv_k=0 \] implies: \[ c_1=`\cdots`{=tex}=c_k=0
\]

Derive the projection of (v) onto a nonzero vector (u): \[
`\operatorname{proj}`{=tex}\_u(v)=`\frac{v\cdot u}{u\cdot u}`{=tex}u \]

Derive Gram--Schmidt for independent vectors (v_1,`\ldots`{=tex},v_k):
\[ u_1=v_1 \] \[ u_j=v_j-`\sum`{=tex}\_{i=1}\^{j-1}
`\frac{v_j\cdot u_i}{u_i\cdot u_i}`{=tex}u_i \]

Then normalise: \[ e_i=`\frac{u_i}{\|u_i\|}`{=tex} \]

Explain why the process fails or becomes unstable when the input vectors
are dependent or nearly dependent.

### Rust exercises

1.  Implement linear-combination evaluation.
2.  Implement a small-dimensional independence check using elimination.
3.  Implement Gram--Schmidt for floating-point vectors.
4.  Detect zero or near-zero intermediate vectors.
5.  Add tests verifying that output vectors are orthogonal and span the
    same subspace for valid inputs.
6.  Write a note explaining why numerical rank can be sensitive to
    tolerance.

### Research and reading materials

-   MIT OCW 18.06, especially vector spaces, independence, and
    orthogonality.
-   *Linear Algebra Done Right*, Sheldon Axler.
-   *Numerical Linear Algebra*, Lloyd N. Trefethen and David Bau.

### Assessment

Given a set of vectors, identify a basis for their span, determine the
dimension, and produce an orthonormal basis where possible. Explain each
step.

------------------------------------------------------------------------

# Part II --- Number Theory and Algebraic Structures

## Chapter 4 --- Divisibility, primes, gcd, and Euclidean algorithms

**Suggested duration:** 2 weeks

### Objectives

-   Understand divisibility and prime factorisation.
-   Derive the Euclidean and extended Euclidean algorithms.
-   Implement efficient integer arithmetic routines.
-   Understand why gcd and modular inverses matter in cryptography.

### Key concepts

-   Divisibility.
-   Prime numbers and factorisation.
-   Greatest common divisor.
-   Euclidean algorithm.
-   Bézout's identity.
-   Extended Euclidean algorithm.
-   Integer overflow and checked arithmetic.

### Mathematical derivations

If (a=bq+r), where (0`\le `{=tex}r\<\|b\|), then: \[
`\gcd`{=tex}(a,b)=`\gcd`{=tex}(b,r) \]

Repeatedly applying this identity yields the Euclidean algorithm.

The extended algorithm finds (x,y) such that: \[ ax+by=`\gcd`{=tex}(a,b)
\]

When (`\gcd`{=tex}(a,m)=1), Bézout's identity gives: \[ ax+my=1 \] and
therefore: \[ ax`\equiv1`{=tex}`\pmod `{=tex}m \]

So (x) is a modular inverse of (a) modulo (m).

### Rust exercises

1.  Implement `gcd` for unsigned integers.
2.  Implement extended gcd and return Bézout coefficients.
3.  Verify the Bézout identity with property tests.
4.  Implement a prime sieve for a bounded range.
5.  Handle zero, equal inputs, and maximum integer values safely.
6.  Document overflow behaviour and use checked operations where needed.

### Research and reading materials

-   *A Computational Introduction to Number Theory and Algebra*, Victor
    Shoup: https://www.shoup.net/ntb/
-   *Elementary Number Theory*, David M. Burton.
-   Rust integer documentation:
    https://doc.rust-lang.org/std/primitive.u64.html

### Assessment

Explain why the Euclidean algorithm terminates. Implement extended gcd
and use it to find modular inverses for coprime pairs.

------------------------------------------------------------------------

## Chapter 5 --- Modular arithmetic, groups, rings, and fields

**Suggested duration:** 2 weeks

### Objectives

-   Work confidently with congruences.
-   Understand modular addition, multiplication, powers, and inverses.
-   Understand the algebraic structures used in cryptographic
    constructions.
-   Distinguish arithmetic modulo a prime from arithmetic modulo a
    composite.

### Key concepts

-   Congruence classes.
-   Modular reduction.
-   Modular exponentiation.
-   Multiplicative inverses.
-   Fermat's little theorem.
-   Euler's theorem and Euler's totient function.
-   Groups, rings, and fields.
-   Finite fields.

### Mathematical derivations

Define congruence: \[ a`\equiv `{=tex}b`\pmod `{=tex}m
`\iff `{=tex}m`\mid`{=tex}(a-b) \]

Derive repeated-squaring modular exponentiation. For exponent (e): - If
(e) is even, (a^e=(a^{e/2})\^2). - If (e) is odd,
(a^e=a(a^{(e-1)/2})\^2).

For prime (p) and (a`\not`{=tex}`\equiv0`{=tex}`\pmod `{=tex}p),
Fermat's little theorem states: \[
a\^{p-1}`\equiv1`{=tex}`\pmod `{=tex}p \]

Explain why every nonzero element of (`\mathbb{Z}`{=tex}\_p) has a
multiplicative inverse when (p) is prime, while this is not true for
every nonzero element modulo a composite number.

### Rust exercises

1.  Implement modular addition and multiplication with overflow-safe
    strategies.
2.  Implement modular exponentiation by repeated squaring.
3.  Implement modular inverse using extended gcd.
4.  Implement a small finite-field type for prime moduli.
5.  Test field identities and reject invalid moduli.
6.  Compare naive exponentiation with repeated squaring.

### Research and reading materials

-   Shoup, *A Computational Introduction to Number Theory and Algebra*:
    https://www.shoup.net/ntb/
-   *A Course in Number Theory and Cryptography*, Neal Koblitz.
-   SageMath reference manual: https://doc.sagemath.org/

### Assessment

Explain the difference between a ring and a field. Demonstrate why
modular inverses exist for nonzero elements modulo a prime, and provide
a counterexample for a composite modulus.

------------------------------------------------------------------------

## Chapter 6 --- Polynomials, quotient rings, and finite-field polynomial arithmetic

**Suggested duration:** 2 weeks

### Objectives

-   Treat polynomials as algebraic objects with coefficients in a field
    or ring.
-   Implement polynomial addition and multiplication.
-   Understand polynomial reduction modulo another polynomial.
-   Prepare for polynomial rings used in lattice-based cryptography.

### Key concepts

-   Polynomial representation.
-   Degree and coefficients.
-   Polynomial addition and multiplication.
-   Polynomial division and remainder.
-   Irreducible polynomials.
-   Quotient rings.
-   Rings such as (`\mathbb{Z}`{=tex}\_q\[x\]/(f(x))).

### Mathematical derivations

For: \[ a(x)=`\sum`{=tex}\_i a_ix\^i,`\qquad `{=tex}b(x)=`\sum`{=tex}\_j
b_jx\^j \]

derive polynomial multiplication: \[
a(x)b(x)=`\sum`{=tex}*k`\left`{=tex}(`\sum`{=tex}*{i+j=k}a_ib_j`\right`{=tex})x\^k
\]

Explain reduction modulo a polynomial (f(x)): two polynomials represent
the same quotient-ring element if their difference is divisible by
(f(x)).

Study the special case: \[ R_q=`\mathbb{Z}`{=tex}\_q\[x\]/(x\^n+1) \]

Show how the relation (x\^n`\equiv-1`{=tex}) changes high-degree terms
during reduction.

### Rust exercises

1.  Implement a polynomial type with coefficients stored in a vector.
2.  Implement addition and schoolbook multiplication.
3.  Implement polynomial long division over a field.
4.  Implement reduction modulo (x\^n+1).
5.  Add tests for coefficient normalisation and zero polynomials.
6.  Compare schoolbook multiplication against a simple reference
    implementation.

### Research and reading materials

-   Shoup, *A Computational Introduction to Number Theory and Algebra*.
-   SageMath polynomial rings documentation: https://doc.sagemath.org/
-   *A First Course in Abstract Algebra*, John B. Fraleigh.

### Assessment

Represent elements of (`\mathbb{Z}`{=tex}\_q\[x\]/(x\^n+1)), multiply
two small examples by hand, and verify the Rust result.

------------------------------------------------------------------------

# Part III --- Lattices and Computational Geometry

## Chapter 7 --- Lattices, bases, and geometry

**Suggested duration:** 2 weeks

### Objectives

-   Understand a lattice as a discrete additive subgroup of Euclidean
    space.
-   Understand how different bases can generate the same lattice.
-   Relate lattice basis matrices to determinant and volume.
-   Implement low-dimensional lattice operations.

### Key concepts

-   Integer linear combinations.
-   Lattice basis.
-   Rank and dimension.
-   Basis change by unimodular matrices.
-   Fundamental parallelepiped.
-   Determinant and covolume.
-   Gram matrix.
-   Geometric intuition in dimensions 2 and 3.

### Mathematical derivations

For linearly independent basis vectors (b_1,`\ldots`{=tex},b_n), define:
\[
L(B)=`\left`{=tex}{`\sum`{=tex}\_{i=1}\^{n}z_ib_i:z_i`\in`{=tex}`\mathbb{Z}`{=tex}`\right`{=tex}}
\]

With basis vectors as columns of matrix (B): \[
L(B)={Bz:z`\in`{=tex}`\mathbb{Z}`{=tex}\^n} \]

For a full-rank lattice in (`\mathbb{R}`{=tex}\^n), derive: \[
`\det`{=tex}(L)=\|`\det`{=tex}(B)\| \]

Explain why changing the basis by an integer matrix (U) with determinant
(`\pm1`{=tex}) preserves the lattice: \[ B'=BU \]

### Rust exercises

1.  Implement a lattice basis type backed by a matrix.
2.  Enumerate lattice points in a bounded coefficient region.
3.  Calculate determinant for small integer matrices.
4.  Verify that unimodular basis changes preserve generated lattice
    points.
5.  Visualise two-dimensional lattices using a separate plotting script
    or exported data.
6.  Record how basis quality affects the size of coefficients needed to
    represent a point.

### Research and reading materials

-   *An Introduction to Mathematical Cryptography*, Hoffstein, Pipher,
    and Silverman.
-   *A Course in Computational Algebraic Number Theory*, Henri Cohen.
-   Lattice-based cryptography survey material from the IACR ePrint
    archive: https://eprint.iacr.org/

### Assessment

Construct two different bases for the same two-dimensional lattice.
Prove that the change-of-basis matrix is unimodular and verify the
determinant is unchanged in absolute value.

------------------------------------------------------------------------

## Chapter 8 --- Gram--Schmidt, shortest vectors, and closest vectors

**Suggested duration:** 2 weeks

### Objectives

-   Apply Gram--Schmidt to lattice bases.
-   Understand the Shortest Vector Problem (SVP) and Closest Vector
    Problem (CVP).
-   Distinguish exact solutions from approximations.
-   Build small-dimensional reference solvers.

### Key concepts

-   Gram--Schmidt orthogonalisation of basis vectors.
-   Gram--Schmidt coefficients.
-   SVP.
-   CVP.
-   Approximation factors.
-   Enumeration and search bounds.
-   Geometric intuition and dimensionality.

### Mathematical derivations

For basis (b_1,`\ldots`{=tex},b_n), derive the orthogonal vectors: \[
b_i\^*=b_i-`\sum`{=tex}*{j\<i}`\mu`{=tex}*{i,j}b_j\^* \] where: \[
`\mu`{=tex}\_{i,j}=`\frac{\langle b_i,b_j^*\rangle}`{=tex}
{`\langle `{=tex}b_j\^*,b_j\^*`\rangle`{=tex}} \]

SVP asks for a shortest nonzero vector: \[
`\min`{=tex}\_{v`\in `{=tex}L`\setminus`{=tex}{0}}\|v\| \]

CVP asks, for target (t), for: \[ `\min`{=tex}\_{v`\in `{=tex}L}\|t-v\|
\]

Explain why finding a short basis is related to, but not identical to,
solving SVP.

### Rust exercises

1.  Implement Gram--Schmidt for a lattice basis.
2.  Implement brute-force SVP for very small dimensions and bounded
    coefficients.
3.  Implement brute-force CVP for a small target and bounded search
    region.
4.  Compare a nearest-plane heuristic with exact bounded enumeration.
5.  Add explicit limits so experiments cannot accidentally run unbounded
    searches.
6.  Document why bounded brute force is not a general solution to SVP or
    CVP.

### Research and reading materials

-   *A Course in Computational Algebraic Number Theory*, Henri Cohen.
-   *An Introduction to Mathematical Cryptography*, Hoffstein, Pipher,
    and Silverman.
-   Lattice algorithms and references in the Lattice Challenge:
    https://www.latticechallenge.org/

### Assessment

Solve a small SVP and CVP instance by hand and with code. Explain the
gap between a toy solver and algorithms intended for high dimensions.

------------------------------------------------------------------------

## Chapter 9 --- LLL lattice reduction

**Suggested duration:** 2 weeks

### Objectives

-   Understand why lattice basis reduction is useful.
-   Derive the LLL size-reduction and Lovász conditions.
-   Implement a small educational LLL algorithm.
-   Evaluate correctness and numerical stability.

### Key concepts

-   Reduced bases.
-   Size reduction.
-   Gram--Schmidt coefficients.
-   Lovász condition.
-   Parameter (`\delta`{=tex}).
-   Basis swaps.
-   Complexity and approximation guarantees.
-   Floating-point versus exact arithmetic.

### Mathematical derivations

For adjacent basis vectors, the size-reduction condition is: \[
\|`\mu`{=tex}\_{k,j}\|`\leq`{=tex}`\frac12`{=tex},`\qquad `{=tex}j\<k \]

A common Lovász condition is: \[
`\delta`{=tex}\|b\_{k-1}^*\|\^2\ `\leq`{=tex}\ \|b_k\^*\|^2+`\mu`{=tex}\_{k,k-1}^2\|b\_{k-1}^\*\|\^2
\] with: \[ `\frac14`{=tex}\<`\delta`{=tex}\<1 \]

Work through a small two- or three-dimensional example. Explain how size
reduction and swapping improve the basis.

### Rust exercises

1.  Implement an educational LLL algorithm for small integer bases.
2.  Start with exact integer basis vectors and carefully manage rational
    or floating-point Gram--Schmidt values.
3.  Check size-reduction and Lovász conditions after reduction.
4.  Test that the reduced basis generates the same lattice.
5.  Benchmark a few small instances and report input dimension and
    coefficient size.
6.  Document numerical limitations and why a production-grade
    implementation requires more careful arithmetic.

### Research and reading materials

-   A. K. Lenstra, H. W. Lenstra Jr., and L. Lovász, "Factoring
    Polynomials with Rational Coefficients" (1982).
-   fplll library and documentation: https://github.com/fplll/fplll
-   SageMath LLL documentation: https://doc.sagemath.org/

### Assessment

Reduce at least three small bases, verify lattice preservation, and
explain every size-reduction and swap in one worked example.

------------------------------------------------------------------------

# Part IV --- Learning With Errors and Structured Lattices

## Chapter 10 --- Probability, noise, and linear algebra modulo q

**Suggested duration:** 2 weeks

### Objectives

-   Understand probability distributions used to model error.
-   Work with vectors and matrices modulo (q).
-   Understand how noise changes a linear equation.
-   Build the computational foundation for LWE experiments.

### Key concepts

-   Random variables and distributions.
-   Discrete and continuous distributions.
-   Modular vector and matrix arithmetic.
-   Sampling and reproducibility.
-   Error vectors.
-   Statistical summaries and histograms.
-   Parameter separation: dimension, modulus, and noise.

### Mathematical derivations

A noiseless modular linear system has: \[ b=As`\pmod `{=tex}q \]

An LWE-style sample has: \[ b=As+e`\pmod `{=tex}q \] where: - (A) is a
public matrix, - (s) is a secret vector, - (e) is an error vector, - (q)
is a modulus.

Explain that the error term is not an implementation nuisance: it is
central to the hardness assumption.

Explore how changing the error distribution and magnitude affects the
sample distribution. Do not assume that a toy distribution or parameter
set provides cryptographic security.

### Rust exercises

1.  Implement modular vectors and matrices.
2.  Implement deterministic experiment sampling from a seeded,
    non-cryptographic RNG.
3.  Generate noiseless and noisy linear samples.
4.  Record distributions and compare sample statistics.
5.  Add parameter validation and avoid accidental integer overflow.
6.  Clearly separate experimental randomness from cryptographic
    randomness.

### Research and reading materials

-   Oded Regev, "On Lattices, Learning with Errors, Random Linear Codes,
    and Cryptography" (2005):
    https://cims.nyu.edu/\~regev/papers/qcrypto.pdf
-   Shoup, *A Computational Introduction to Number Theory and Algebra*.
-   *Introduction to Probability*, Dimitri P. Bertsekas and John N.
    Tsitsiklis.

### Assessment

Generate samples from a noiseless and a noisy system. Explain which
information is public, which is secret, and why the error term changes
the problem.

------------------------------------------------------------------------

## Chapter 11 --- Learning With Errors: search, decision, and toy attacks

**Suggested duration:** 2 weeks

### Objectives

-   State the LWE problem precisely.
-   Distinguish Search-LWE from Decision-LWE.
-   Understand the role of dimension, modulus, and error.
-   Explore toy attacks without confusing them with practical
    cryptanalysis.

### Key concepts

-   Search-LWE.
-   Decision-LWE.
-   Sample generation.
-   Secret distributions.
-   Error distributions.
-   Distinguishing experiments.
-   Brute force and parameter dependence.
-   Reduction-based security reasoning at a conceptual level.

### Mathematical derivations

For Search-LWE, given samples: \[
(a_i,`\langle `{=tex}a_i,s`\rangle`{=tex}+e_i)`\in`{=tex}`\mathbb{Z}`{=tex}\_q\^n`\times`{=tex}`\mathbb{Z}`{=tex}\_q
\] recover (s), subject to the specified distributions.

For Decision-LWE, distinguish samples generated with the LWE relation
from uniformly random pairs.

Work through a tiny example where the secret space is deliberately
small. Show why brute force may recover the secret in a toy instance and
why this does not imply that appropriately parameterised schemes are
breakable.

### Rust exercises

1.  Implement a toy Search-LWE generator.
2.  Implement a brute-force solver for deliberately tiny parameters.
3.  Implement a toy distinguishing experiment and measure empirical
    accuracy.
4.  Repeat experiments with different dimensions and noise levels.
5.  Plot or export results, recording the seed and parameters.
6.  Write a clear warning explaining why these experiments are
    educational and not attacks on deployed cryptography.

### Research and reading materials

-   Regev (2005), "On Lattices, Learning with Errors, Random Linear
    Codes, and Cryptography."
-   Chris Peikert, "A Decade of Lattice Cryptography" (2016):
    https://web.eecs.umich.edu/\~cpeikert/pubs/lattice-survey.pdf
-   IACR ePrint: https://eprint.iacr.org/

### Assessment

Explain Search-LWE and Decision-LWE without notes. Reproduce a toy
experiment and interpret its results without making claims about
production security.

------------------------------------------------------------------------

## Chapter 12 --- Ring-LWE, Module-LWE, and the Number Theoretic Transform

**Suggested duration:** 2 weeks

### Objectives

-   Understand why polynomial structure can make lattice schemes more
    efficient.
-   Understand Ring-LWE and Module-LWE at a conceptual and algebraic
    level.
-   Implement polynomial multiplication in quotient rings.
-   Understand the role of the Number Theoretic Transform (NTT).

### Key concepts

-   Polynomial quotient rings.
-   Ring-LWE.
-   Module-LWE.
-   Structured versus unstructured lattices.
-   Negacyclic convolution.
-   Roots of unity.
-   NTT and inverse NTT.
-   Parameter and implementation constraints.

### Mathematical derivations

Start from: \[ R_q=`\mathbb{Z}`{=tex}\_q\[x\]/(x\^n+1) \]

Explain how polynomial multiplication is performed modulo both (q) and
(x\^n+1). Derive negacyclic convolution for small (n).

Study the NTT as a structured transform that can convert a suitable
polynomial multiplication into pointwise multiplication in a transform
domain. Identify the conditions required for suitable roots of unity and
explain why not every modulus and dimension supports the same transform.

Explain at a high level how Module-LWE uses vectors of polynomials over
a ring, adding a module dimension between plain LWE and Ring-LWE.

### Rust exercises

1.  Implement schoolbook negacyclic polynomial multiplication.
2.  Build an NTT implementation only after deriving its required roots
    and modular conditions.
3.  Compare NTT output with schoolbook multiplication for small valid
    parameter sets.
4.  Implement a toy Module-LWE sample generator.
5.  Add property tests for multiplication and inverse-transform
    consistency.
6.  Document all assumptions about modulus, polynomial degree, and roots
    of unity.

### Research and reading materials

-   Vadim Lyubashevsky, Chris Peikert, and Oded Regev, "On Ideal
    Lattices and Learning with Errors over Rings" (2010).
-   Chris Peikert, "A Decade of Lattice Cryptography" (2016).
-   NIST FIPS 203 for the standardised ML-KEM construction:
    https://csrc.nist.gov/pubs/fips/203/final

### Assessment

Explain the relationship among LWE, Ring-LWE, and Module-LWE. Verify a
small polynomial multiplication using two independent methods.

------------------------------------------------------------------------

# Part V --- Standardised Post-Quantum Cryptography

## Chapter 13 --- PQC landscape, security claims, and standards literacy

**Suggested duration:** 1 week

### Objectives

-   Understand the motivation for post-quantum cryptography.
-   Distinguish key establishment from digital signatures.
-   Learn how to read a cryptographic standard.
-   Understand the limits of security categories and benchmark claims.

### Key concepts

-   Public-key cryptography and quantum threat models.
-   Shor's algorithm and the threat to widely used factoring and
    discrete-logarithm systems.
-   Grover's algorithm and its different implications for symmetric
    cryptography.
-   Harvest-now-decrypt-later risk.
-   KEMs and digital signatures.
-   Security categories and parameter sets.
-   Standards, test vectors, and conformance.

### Mathematical and conceptual derivations

Explain at a conceptual level why Shor's algorithm changes the security
outlook for RSA and elliptic-curve cryptography, while Grover's
algorithm does not have the same effect on symmetric cryptography.

Distinguish: - **Key encapsulation:** establish a shared secret over a
public channel. - **Digital signature:** authenticate a message and
support integrity and non-repudiation properties under the scheme's
model. - **Encryption:** protect message confidentiality.

Do not treat these primitives as interchangeable.

### Rust exercises

1.  Build a small command-line inventory of cryptographic algorithms
    used by a hypothetical application.
2.  Label each primitive by purpose: key establishment, signature,
    symmetric encryption, hash, or MAC.
3.  Write a standard-reading template capturing scope, parameters,
    encoding, failure behaviour, and test vectors.
4.  Create a glossary of PQC terminology.

### Research and reading materials

-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   NIST FIPS 203 (ML-KEM): https://csrc.nist.gov/pubs/fips/203/final
-   NIST FIPS 204 (ML-DSA): https://csrc.nist.gov/pubs/fips/204/final
-   NIST FIPS 205 (SLH-DSA): https://csrc.nist.gov/pubs/fips/205/final
-   NISTIR 8105, *Report on Post-Quantum Cryptography*:
    https://csrc.nist.gov/pubs/ir/8105/final

### Assessment

Write a two-page technical briefing explaining the quantum threat, the
difference between KEMs and signatures, and why standards-based
migration is a systems problem rather than a simple algorithm
replacement.

------------------------------------------------------------------------

## Chapter 14 --- ML-KEM: Module-Lattice-Based Key Encapsulation

**Suggested duration:** 2 weeks

### Objectives

-   Understand the purpose and high-level structure of ML-KEM.
-   Read FIPS 203 carefully.
-   Understand key generation, encapsulation, and decapsulation.
-   Integrate an established implementation in Rust without inventing a
    cryptographic primitive.

### Key concepts

-   KEM security goals.
-   Key generation.
-   Encapsulation and decapsulation.
-   Shared-secret handling.
-   Parameter sets.
-   Encapsulation key and decapsulation key.
-   Ciphertext validation and implicit rejection.
-   Test vectors and conformance.

### Mathematical and standards study

Read FIPS 203 in order. Build a map of: 1. Definitions and notation. 2.
Parameter sets. 3. Underlying module-lattice operations. 4.
Key-generation procedure. 5. Encapsulation procedure. 6. Decapsulation
procedure. 7. Input checks and failure behaviour. 8. Test vectors and
implementation considerations.

Do not replace the standard's exact algorithms with a remembered or
simplified description. Your notes should distinguish the mathematical
intuition from the normative specification.

### Rust exercises

1.  Identify a maintained Rust implementation that supports ML-KEM and
    examine its maintenance, API, and security posture.
2.  Write a thin integration layer around the library.
3.  Generate a key pair, encapsulate a shared secret, and decapsulate
    it.
4.  Test that both sides derive the same secret.
5.  Run published test vectors where supported.
6.  Benchmark key generation, encapsulation, and decapsulation
    separately.
7.  Ensure secret material is not printed or written to logs.

### Research and reading materials

-   NIST FIPS 203: https://csrc.nist.gov/pubs/fips/203/final
-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   RustCrypto organisation: https://github.com/RustCrypto
-   IACR ePrint archive: https://eprint.iacr.org/

### Assessment

Produce an integration report that identifies the exact library and
version, supported parameter set, test evidence, benchmark environment,
and limitations. Explain the difference between a successful round trip
and a full security evaluation.

------------------------------------------------------------------------

## Chapter 15 --- ML-DSA: Module-Lattice-Based Digital Signatures

**Suggested duration:** 2 weeks

### Objectives

-   Understand the goals and high-level design of ML-DSA.
-   Read FIPS 204.
-   Integrate signing and verification using a maintained
    implementation.
-   Understand signature formats, context, and verification failures.

### Key concepts

-   Digital signature security goals.
-   Key generation.
-   Signing and verification.
-   Message encoding and context.
-   Parameter sets.
-   Rejection sampling at a conceptual level.
-   Signature size and performance.
-   Verification failure handling.

### Mathematical and standards study

Read FIPS 204 and document: - Key and signature representations. -
Parameter-set differences. - The role of structured lattice
assumptions. - Signing and verification flow. - Input and encoding
requirements. - Normative test vectors.

Explain why a signature algorithm is not a replacement for a KEM and why
a KEM is not a replacement for signatures.

### Rust exercises

1.  Integrate ML-DSA using an established implementation.
2.  Generate a signing and verification key pair.
3.  Sign a message and verify it.
4.  Confirm that altered messages and altered signatures fail
    verification.
5.  Test empty messages, long messages, and context handling as
    specified by the chosen API.
6.  Benchmark key generation, signing, verification, and signature
    sizes.
7.  Keep private keys out of logs and error messages.

### Research and reading materials

-   NIST FIPS 204: https://csrc.nist.gov/pubs/fips/204/final
-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   RustCrypto: https://github.com/RustCrypto
-   IACR ePrint: https://eprint.iacr.org/

### Assessment

Write an interoperability-minded integration report. Demonstrate valid
verification and expected rejection of modified messages. Document the
exact API and encoding assumptions.

------------------------------------------------------------------------

## Chapter 16 --- SLH-DSA and hash-based signatures

**Suggested duration:** 1 week

### Objectives

-   Understand the hash-based signature approach.
-   Read FIPS 205.
-   Compare SLH-DSA with ML-DSA at the systems level.
-   Understand trade-offs in signature size, performance, and design
    assumptions.

### Key concepts

-   Hash-based signatures.
-   Stateless hash-based signatures.
-   Merkle trees and authentication paths.
-   Parameter sets.
-   Signature size and computational cost.
-   Hash-function assumptions.
-   Algorithm agility.

### Mathematical and conceptual derivations

Study how one-time signatures and Merkle-tree authentication can be
combined to form a stateless hash-based signature construction. Focus on
the conceptual composition and the role of hash functions; use FIPS 205
for normative details.

Compare the engineering properties of ML-DSA and SLH-DSA without
declaring one universally superior.

### Rust exercises

1.  Read FIPS 205 and create a structured summary.
2.  Integrate an established SLH-DSA implementation if a maintained and
    suitable Rust implementation is available.
3.  Verify signatures and negative test cases.
4.  Compare signature sizes and operation times with ML-DSA under the
    same benchmark conditions.
5.  Document library support gaps rather than silently substituting
    another scheme.

### Research and reading materials

-   NIST FIPS 205: https://csrc.nist.gov/pubs/fips/205/final
-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   *Post-Quantum Cryptography*, Bernstein, Buchmann, and Dahmen (eds.).

### Assessment

Produce a comparative note explaining the different design foundations
and practical trade-offs of ML-DSA and SLH-DSA.

------------------------------------------------------------------------

# Part VI --- Secure Systems Engineering and Applied Research

## Chapter 17 --- Cryptographic implementation security

**Suggested duration:** 2 weeks

### Objectives

-   Understand why mathematical correctness is not sufficient for
    cryptographic security.
-   Identify implementation-level attack surfaces.
-   Understand constant-time programming and side-channel risks.
-   Establish safe boundaries for Rust cryptographic integration.

### Key concepts

-   Functional correctness versus security.
-   Timing side channels.
-   Cache and memory-access side channels.
-   Power and electromagnetic leakage (conceptual).
-   Fault attacks (conceptual).
-   Randomness and entropy.
-   Secret handling and zeroisation.
-   Error oracles.
-   Dependency and supply-chain risk.
-   Fuzzing and malformed-input handling.

### Mathematical and engineering study

Study how an algorithm can be mathematically correct while leaking
information through execution time or memory access patterns.

Understand the difference between: - Constant-time intent. -
Constant-time source-level coding patterns. - Compiler-generated machine
code. - Evidence from testing and analysis.

Do not claim constant-time behaviour based only on source inspection.

### Rust exercises

1.  Audit your integration layer for accidental secret logging and debug
    formatting.
2.  Add fuzz tests for public input parsers and serialization
    boundaries.
3.  Run dependency audits and document findings.
4.  Inspect documentation for randomness requirements.
5.  Review how secret key material is stored, copied, and destroyed.
6.  Write a threat model for a small service using ML-KEM and ML-DSA.

### Research and reading materials

-   *Cryptography Engineering*, Ferguson, Schneier, and Kohno.
-   *Real-World Cryptography*, David Wong.
-   RustSec Advisory Database: https://rustsec.org/
-   cargo-audit: https://github.com/RustSec/rustsec
-   NIST Cryptographic Standards and Guidelines:
    https://csrc.nist.gov/projects/cryptographic-standards-and-guidelines

### Assessment

Submit a threat model and implementation review. List what you have
tested, what you have not tested, and what would require specialist
audit or hardware-level analysis.

------------------------------------------------------------------------

## Chapter 18 --- Hybrid key establishment, protocols, and interoperability

**Suggested duration:** 2 weeks

### Objectives

-   Understand how PQC primitives fit into real protocols.
-   Study hybrid key establishment.
-   Understand negotiation, downgrade risks, transcript binding, and
    interoperability.
-   Build a prototype around established libraries and protocol
    components.

### Key concepts

-   Key exchange and KEM integration.
-   Hybrid classical/PQC key establishment.
-   Key derivation functions.
-   Transcript binding.
-   Algorithm negotiation.
-   Downgrade resistance.
-   Protocol versioning.
-   Interoperability testing.
-   TLS and protocol ecosystem.

### Mathematical and protocol derivations

Study how independently established secrets may be combined through a
suitable key derivation function. Understand why simply concatenating
secrets is not automatically a secure combiner.

Study the protocol's exact combiner and transcript-binding rules from
its specification. Do not invent a hybrid protocol for production use.

### Rust exercises

1.  Build a local client/server prototype using a documented, supported
    hybrid mechanism where available.
2.  Keep the KEM integration separate from the application protocol.
3.  Test negotiation success and failure.
4.  Test malformed and unexpected inputs.
5.  Record interoperability results against another implementation if
    feasible.
6.  Document downgrade and fallback behaviour.

### Research and reading materials

-   IETF RFC Editor: https://www.rfc-editor.org/
-   IETF TLS working group: https://datatracker.ietf.org/wg/tls/
-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   Relevant current protocol drafts and standards, checked at
    implementation time.

### Assessment

Produce a protocol design note that explains the negotiated algorithms,
combiner, transcript binding, downgrade protections, and
interoperability evidence. If no suitable maintained hybrid mechanism is
available, submit a design study rather than inventing a production
protocol.

------------------------------------------------------------------------

## Chapter 19 --- PQC migration engineering and cryptographic inventory

**Suggested duration:** 2 weeks

### Objectives

-   Treat PQC migration as an organisational and systems-engineering
    problem.
-   Build a cryptographic inventory.
-   Identify long-lived sensitive data and harvest-now-decrypt-later
    exposure.
-   Produce a prioritised migration plan.

### Key concepts

-   Cryptographic inventory.
-   Data lifetime and confidentiality lifetime.
-   Algorithm agility.
-   Dependency mapping.
-   Certificate and key lifecycle.
-   Protocol and vendor dependencies.
-   Interoperability constraints.
-   Migration risk and prioritisation.

### Derivation and analysis framework

For each system, record:

-   Data being protected.
-   Confidentiality or integrity requirement.
-   Current cryptographic algorithm and key size.
-   Where keys are generated, stored, rotated, and retired.
-   Protocol and dependency owners.
-   Expected data lifetime.
-   Required interoperability.
-   Migration constraints.

Prioritise systems using the combination of data sensitivity,
confidentiality lifetime, exposure, and migration lead time. Do not use
a single generic score without explaining its assumptions.

### Rust exercises

1.  Define a machine-readable cryptographic inventory schema.
2.  Build a CLI that parses a manually supplied inventory file.
3.  Report classical public-key algorithms and their uses.
4.  Add fields for owner, dependency, data lifetime, and migration
    status.
5.  Generate a human-readable migration report.
6.  Add tests for unknown algorithms and incomplete records.

### Research and reading materials

-   NIST PQC project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   NIST CSWP 39, *Considerations for Achieving Crypto Agility*:
    https://csrc.nist.gov/pubs/cswp/39/final
-   NISTIR 8105: https://csrc.nist.gov/pubs/ir/8105/final
-   IETF RFCs and current migration guidance relevant to the target
    environment.

### Assessment

Create a sample cryptographic inventory and a prioritised migration plan
for a hypothetical fintech or healthcare application. Clearly identify
assumptions and unknowns.

------------------------------------------------------------------------

## Chapter 20 --- Benchmarking, reproducibility, and technical communication

**Suggested duration:** 1 week

### Objectives

-   Design meaningful benchmarks.
-   Separate performance measurements from security claims.
-   Produce reproducible technical reports.
-   Communicate results to engineering and business audiences.

### Key concepts

-   Benchmark design.
-   Warm-up and repeated measurements.
-   Latency and throughput.
-   Percentiles and variance.
-   Hardware and compiler metadata.
-   Allocation and memory usage.
-   Benchmark contamination.
-   Reproducibility.
-   Technical writing.

### Rust exercises

1.  Benchmark vector and matrix operations.
2.  Benchmark lattice experiments only at tractable dimensions.
3.  Benchmark ML-KEM and signature operations using maintained
    libraries.
4.  Record CPU, OS, Rust version, compiler flags, crate versions, and
    parameters.
5.  Report median and spread; avoid reporting a single best run.
6.  Create a script that reproduces the benchmark suite.

### Research and reading materials

-   Criterion.rs: https://github.com/criterion-rs/criterion.rs
-   Rust performance guidance: https://nnethercote.github.io/perf-book/
-   *The Art of Computer Systems Performance Analysis*, Raj Jain.

### Assessment

Publish a benchmark report with reproducible commands, environment
details, results, and limitations. Explicitly state that performance is
not evidence of cryptographic security.

------------------------------------------------------------------------

# Part VII --- Capstone and Research Direction

## Chapter 21 --- VectorLab capstone: a PQC engineering and research toolkit

**Suggested duration:** 2--4 weeks

### Objectives

-   Integrate the mathematics, Rust engineering, and PQC knowledge
    developed throughout the curriculum.
-   Produce a coherent public portfolio project.
-   Demonstrate research discipline and responsible cryptographic
    engineering.
-   Identify a follow-on specialisation.

### Capstone scope

Build a command-line research toolkit with clearly separated modules:

1.  **Math foundations:** vectors, matrices, modular arithmetic, and
    polynomial operations.
2.  **Lattice laboratory:** basis representation, Gram--Schmidt, bounded
    SVP/CVP experiments, and educational LLL.
3.  **LWE laboratory:** toy sample generation, controlled experiments,
    and parameter visualisation.
4.  **PQC integration:** wrappers around maintained implementations for
    supported standardised algorithms.
5.  **Inventory tool:** parse and report a sample cryptographic
    inventory.
6.  **Reporting:** generate reproducible experiment and benchmark
    reports.

### Required deliverables

-   Working Rust workspace.
-   Architecture document.
-   Mathematical derivation notes.
-   Tests and reproducible fixtures.
-   Research paper reviews.
-   Benchmark report.
-   Threat model.
-   Clear security disclaimer.
-   Demonstration and final technical report.

### Research questions to investigate

Choose one question and investigate it carefully:

-   How do changes in LWE dimension, modulus, and noise affect a toy
    experiment?
-   What are the practical trade-offs between polynomial multiplication
    approaches for small parameter sets?
-   How do basis quality and coefficient size affect the runtime of
    educational lattice-reduction experiments?
-   What integration issues arise when adding ML-KEM to an existing Rust
    service?
-   What information is needed to make a cryptographic inventory useful
    for a PQC migration?
-   How do ML-DSA and SLH-DSA differ in operational trade-offs for a
    defined application?

### Assessment rubric

  ------------------------------------------------------------------------
  Area                                        Weight Evidence
  --------------------- ---------------------------- ---------------------
  Mathematical                                   25% Correct derivations
  understanding                                      and explanations

  Rust engineering                               20% API design,
                                                     correctness,
                                                     maintainability

  Testing and                                    15% Unit, property,
  reproducibility                                    integration, and
                                                     reproducible tests

  Research quality                               15% Critical reading,
                                                     evidence, limitations

  Security discipline                            15% Threat model, safe
                                                     integration, honest
                                                     claims

  Communication                                  10% Documentation,
                                                     report, demonstration
  ------------------------------------------------------------------------

A strong capstone is not the one with the most features. It is the one
whose claims are precise, whose results can be reproduced, and whose
limitations are clearly stated.

------------------------------------------------------------------------

# 4. Suggested 36-week sequence

This is a planning baseline. Extend any chapter that has not met its
assessment criteria.

  -----------------------------------------------------------------------
  Weeks                   Chapter                 Main output
  ----------------------- ----------------------- -----------------------
  1                       0\. Rust and tooling    Workspace, CI,
                                                  reproducible experiment

  2--3                    1\. Vectors             Vector crate and
                                                  property tests

  4--5                    2\. Matrices            Matrix operations and
                                                  linear solver

  6--7                    3\. Vector spaces and   Independence and
                          basis                   Gram--Schmidt

  8--9                    4\. Integer number      gcd and extended gcd
                          theory                  

  10--11                  5\. Modular arithmetic  Modular arithmetic
                          and fields              module

  12--13                  6\. Polynomial algebra  Polynomial and
                                                  quotient-ring
                                                  operations

  14--15                  7\. Lattices            Lattice basis and
                                                  determinant

  16--17                  8\. SVP and CVP         Bounded educational
                                                  solvers

  18--19                  9\. LLL                 Educational LLL
                                                  implementation

  20--21                  10\. Probability and    LWE sample generator
                          modular systems         foundation

  22--23                  11\. LWE                Toy Search/Decision
                                                  experiments

  24--25                  12\. Ring/Module-LWE    Polynomial arithmetic
                          and NTT                 experiments

  26                      13\. PQC landscape      Standards map and
                                                  briefing

  27--28                  14\. ML-KEM             Standards-based
                                                  integration

  29--30                  15\. ML-DSA             Signing and
                                                  verification
                                                  integration

  31                      16\. SLH-DSA            Comparative study and
                                                  integration if
                                                  supported

  32                      17\. Implementation     Threat model and review
                          security                

  33                      18\. Protocols and      Local prototype or
                          hybrid key              design study
                          establishment           

  34                      19\. Migration          Inventory CLI and
                          engineering             migration report

  35                      20\. Benchmarking       Reproducible benchmark
                                                  report

  36                      21\. Capstone           Public release and
                                                  technical report
  -----------------------------------------------------------------------

------------------------------------------------------------------------

# 5. Repository structure

Use the following as the public repository's target structure. Create
directories as they become relevant; do not create empty crates for
chapters you have not reached.

``` text
vectorlab/
├── README.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── CHANGELOG.md
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── .gitignore
├── .editorconfig
├── .github/
│   ├── workflows/
│   │   ├── ci.yml
│   │   ├── security-audit.yml
│   │   └── documentation.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── research_question.md
│   └── PULL_REQUEST_TEMPLATE.md
├── curriculum/
│   ├── README.md
│   ├── vectorlab-curriculum.md
│   └── assessment/
├── docs/
│   ├── architecture/
│   ├── mathematical-foundations/
│   ├── implementation-notes/
│   ├── glossary.md
│   └── references.md
├── crates/
│   ├── vectorlab-core/
│   ├── vectorlab-number-theory/
│   ├── vectorlab-lattice/
│   ├── vectorlab-lwe/
│   ├── vectorlab-pqc/
│   └── vectorlab-cli/
├── experiments/
│   ├── linear-algebra/
│   ├── modular-arithmetic/
│   ├── lattice-reduction/
│   ├── lwe/
│   └── pqc-benchmarks/
├── research/
│   ├── papers/
│   ├── paper-reviews/
│   ├── algorithm-analysis/
│   ├── security-assumptions/
│   └── open-questions/
├── benchmarks/
│   ├── vector-operations/
│   ├── matrix-operations/
│   ├── lattice-operations/
│   └── pqc/
├── tests/
│   ├── integration/
│   ├── property/
│   ├── vectors/
│   └── interoperability/
├── fixtures/
│   ├── mathematical/
│   └── cryptographic/
└── scripts/
    ├── setup.sh
    └── run-experiments.sh
```

### Repository organisation principles

-   `curriculum/` contains the learning path, objectives, exercises, and
    assessments.
-   `crates/` contains reusable Rust library code.
-   `experiments/` contains exploratory code that may be incomplete or
    disposable.
-   `research/` contains paper reviews, derivations, and open questions.
-   `benchmarks/` contains repeatable performance experiments and their
    results.
-   `tests/` and `fixtures/` contain verification assets.
-   `docs/` contains stable explanations of architecture and
    implementation decisions.

Do not turn every experiment into a library API. Promote code into a
crate only after its purpose and interface are clear.

### Initial workspace manifest

Start with only the core crate. Add members when the curriculum reaches
them.

``` toml
[workspace]
resolver = "2"
members = [
    "crates/vectorlab-core",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"
repository = "https://github.com/YOUR_GITHUB_USERNAME/vectorlab"

[workspace.dependencies]
```

Use stable Rust. Pin or document the toolchain in `rust-toolchain.toml`.
Keep dependencies minimal, especially in cryptographic code.

### Public repository profile

**Repository name:** `vectorlab`\
**Short description:**
`A build-first Rust research lab for mathematical foundations, lattice algorithms, and post-quantum cryptography.`

Suggested topics:

`rust` · `mathematics` · `linear-algebra` · `number-theory` ·
`lattice-cryptography` · `post-quantum-cryptography` · `cryptography` ·
`systems-programming`

The public README should state that this is a personal learning and
research portfolio, describe the curriculum, show the current milestone,
and prominently distinguish educational experiments from production
cryptography.

------------------------------------------------------------------------

# 6. Release milestones

  -----------------------------------------------------------------------
  Release                 Target                  Completion evidence
  ----------------------- ----------------------- -----------------------
  `v0.1.0`                Mathematical            Vectors, matrices,
                          foundations             tests, notes

  `v0.2.0`                Number theory           gcd, modular
                                                  arithmetic,
                                                  finite-field basics

  `v0.3.0`                Lattice laboratory      Basis operations,
                                                  Gram--Schmidt, bounded
                                                  SVP/CVP, LLL

  `v0.4.0`                LWE laboratory          Toy LWE and polynomial
                                                  experiments

  `v0.5.0`                PQC integration         Standards-based ML-KEM
                                                  and signature
                                                  integrations where
                                                  supported

  `v1.0.0`                Research toolkit        Capstone,
                                                  documentation,
                                                  reproducibility, threat
                                                  model
  -----------------------------------------------------------------------

A release number is a project milestone, not a cryptographic security
certification.

------------------------------------------------------------------------

# 7. Research workflow

For each paper or standard, create a review with this structure:

1.  **Bibliographic details:** title, authors, year, DOI or stable URL.
2.  **Problem:** what question is the work addressing?
3.  **Definitions:** what are the central mathematical objects?
4.  **Assumptions:** what must be true for the result to hold?
5.  **Main result:** what does the work establish?
6.  **Method:** how is the result obtained?
7.  **Limitations:** what is not established?
8.  **Reproduction:** can a small example or experiment be reproduced?
9.  **Questions:** what remains unclear?
10. **Relevance to VectorLab:** what should be implemented, tested, or
    studied next?

When reading a cryptographic paper, distinguish carefully between: - A
theorem and an informal explanation. - A reduction and an implementation
benchmark. - A proposed parameter set and a standardised parameter
set. - A toy experiment and a meaningful security evaluation.

Use the IACR ePrint archive to discover research, but verify publication
status and version history. A preprint is not automatically
peer-reviewed.

------------------------------------------------------------------------

# 8. Core reference library

The following sources form the initial reference collection. Prefer
primary standards and original papers when studying a specific
construction.

## Linear algebra and mathematics

-   MIT OpenCourseWare, 18.06 Linear Algebra:
    https://ocw.mit.edu/courses/18-06-linear-algebra-spring-2010/
-   Gilbert Strang, *Introduction to Linear Algebra*.
-   Sheldon Axler, *Linear Algebra Done Right*.
-   Trefethen and Bau, *Numerical Linear Algebra*.
-   Shoup, *A Computational Introduction to Number Theory and Algebra*:
    https://www.shoup.net/ntb/
-   SageMath documentation: https://doc.sagemath.org/

## Lattices and lattice cryptography

-   Hoffstein, Pipher, and Silverman, *An Introduction to Mathematical
    Cryptography*.
-   Henri Cohen, *A Course in Computational Algebraic Number Theory*.
-   Lenstra, Lenstra, and Lovász, "Factoring Polynomials with Rational
    Coefficients" (1982).
-   Regev, "On Lattices, Learning with Errors, Random Linear Codes, and
    Cryptography" (2005):
    https://cims.nyu.edu/\~regev/papers/qcrypto.pdf
-   Peikert, "A Decade of Lattice Cryptography" (2016):
    https://web.eecs.umich.edu/\~cpeikert/pubs/lattice-survey.pdf
-   fplll: https://github.com/fplll/fplll
-   Lattice Challenge: https://www.latticechallenge.org/

## Post-quantum cryptography standards

-   NIST Post-Quantum Cryptography project:
    https://csrc.nist.gov/projects/post-quantum-cryptography
-   FIPS 203 --- Module-Lattice-Based Key-Encapsulation Mechanism
    Standard (ML-KEM): https://csrc.nist.gov/pubs/fips/203/final
-   FIPS 204 --- Module-Lattice-Based Digital Signature Standard
    (ML-DSA): https://csrc.nist.gov/pubs/fips/204/final
-   FIPS 205 --- Stateless Hash-Based Digital Signature Standard
    (SLH-DSA): https://csrc.nist.gov/pubs/fips/205/final
-   NISTIR 8105 --- Report on Post-Quantum Cryptography:
    https://csrc.nist.gov/pubs/ir/8105/final
-   NIST CSWP 39 --- Considerations for Achieving Crypto Agility:
    https://csrc.nist.gov/pubs/cswp/39/final
-   IACR ePrint archive: https://eprint.iacr.org/

## Rust engineering

-   The Rust Book: https://doc.rust-lang.org/book/
-   Rust standard library: https://doc.rust-lang.org/std/
-   Cargo Book: https://doc.rust-lang.org/cargo/
-   Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
-   Rust Performance Book: https://nnethercote.github.io/perf-book/
-   Criterion.rs: https://github.com/criterion-rs/criterion.rs
-   RustSec: https://rustsec.org/
-   RustCrypto: https://github.com/RustCrypto

------------------------------------------------------------------------

# 9. Research and commercialisation pathways

The first goal is competence and evidence, not immediate product
development. After the capstone, choose one pathway based on the quality
of your work and the needs you identify.

### Path A --- PQC integration engineering

Potential work: - Integrating standardised PQC into existing Rust
services. - Testing interoperability and performance. - Reviewing
cryptographic dependencies. - Building migration prototypes.

Evidence to publish: - A maintained integration example. - Reproducible
tests. - A protocol and threat-model report. - A clear account of
supported libraries and limitations.

### Path B --- Cryptographic inventory and migration tooling

Potential product direction: - Discover cryptographic algorithms in
source/configuration inventories. - Map dependencies and data
lifetimes. - Produce migration-readiness reports. - Track remediation
and algorithm agility.

Start with explicit inventory files and manual input. Do not claim
automated discovery is complete until its coverage and false-negative
behaviour have been evaluated.

### Path C --- Applied research

Potential work: - Reproducing selected lattice or LWE experiments. -
Benchmarking implementations under controlled conditions. - Studying
parameter trade-offs from published sources. - Writing careful technical
notes and, eventually, research submissions.

Research output must be honest about assumptions, reproducibility, and
novelty. Reimplementing a known algorithm is useful engineering, but it
is not automatically original research.

------------------------------------------------------------------------

# 10. First 14 days: start here

The first two weeks should establish momentum and a mathematical
baseline.

  -----------------------------------------------------------------------
  Day               Mathematics       Rust task         Written output
  ----------------- ----------------- ----------------- -----------------
  1                 Scalars and       Create            Define a vector
                    vectors           `Vector<N>`       space informally

  2                 Vector addition   Implement `Add`   Work three
                                                        examples by hand

  3                 Scalar            Implement `scale` Verify
                    multiplication                      distributive laws

  4                 Dot product       Implement `dot`   Derive the dot
                                                        product formula

  5                 Norm and distance Implement `norm`  Explain geometric
                                      and `distance`    meaning

  6                 Orthogonality     Implement         Solve
                                      orthogonality     orthogonality
                                      check             exercises

  7                 Review            Tests and         Weekly review
                                      refactoring       

  8                 Matrices          Implement matrix  Define dimensions
                                      storage           and indexing

  9                 Matrix-vector     Implement         Work a 2×2
                    product           `mat_vec_mul`     example

  10                Matrix            Implement         Explain
                    multiplication    `mat_mul`         composition

  11                Identity and      Implement both    Verify identity
                    transpose                           properties

  12                Linear systems    Implement a small Solve a system by
                                      solver            hand

  13                Linear maps       Implement a 2D    Explain the
                                      transformation    geometric effect

  14                Review            Tests and         Chapter 1--2
                                      documentation     checkpoint
  -----------------------------------------------------------------------

### First exercises

Use: \[ u=(3,4),`\qquad `{=tex}v=(1,2) \]

Calculate by hand: 1. (u+v) 2. (u-v) 3. (2u) 4. (u`\cdot `{=tex}v) 5.
(\|u\|\_2) 6. (d(u,v))

Then test whether: \[ a=(2,3),`\qquad `{=tex}b=(3,-2) \] are orthogonal.

Finally answer in your own words:

**What makes a mathematical vector different from a list of numbers?**

Your answer should mention the operations and rules that give the object
its mathematical structure. An array can represent a vector once a
suitable vector-space interpretation has been defined; the array alone
does not establish that structure.

------------------------------------------------------------------------

# 11. Definition of done

VectorLab is progressing well when the repository demonstrates all of
the following:

-   Every completed chapter has notes, exercises, code, and an
    assessment.
-   Mathematical implementations have meaningful tests and documented
    limitations.
-   Experiments record parameters and can be reproduced.
-   Research notes cite primary sources and distinguish fact from
    interpretation.
-   Cryptographic integrations use maintained implementations and
    standards-defined behaviour.
-   No educational implementation is described as production-secure.
-   Benchmarks state their environment and methodology.
-   Public releases explain what is complete, incomplete, and out of
    scope.

**The guiding principle:** build the mathematics into your
understanding, build the experiments into Rust, and build your
professional credibility through reproducible evidence.
