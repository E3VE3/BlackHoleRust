# Physics Model

## Geometry and Units

The model is a static, spherically symmetric Schwarzschild black hole. Set the
Schwarzschild radius Rs and the speed of light c to 1. The event horizon is at
r = 1, the photon sphere at r = 1.5, and the innermost stable circular orbit for
massive matter at r = 3. The disk spans radii 3 to 12.

Physical scales use Rs = 2GM/c^2 and time unit Rs/c. The default mass is 4.3 million
solar masses. Changing mass preserves the normalized geometry, updates physical
distances and periods, and leaves the dimensionless animation rate unchanged.

## Light Rays

Rays are traced backward from a static observer. For affine parameter lambda,
position x, and conserved squared angular momentum L^2, the ray equation is:

```text
d^2 x / d lambda^2 = -3 L^2 x / (2 r^5)
```

This equation describes Schwarzschild null geodesics in Cartesian-like spatial
coordinates. The initial local camera direction is converted to affine velocity
using the observer's lapse sqrt(1 - 1/r). A second-order midpoint integrator
uses radial adaptive step sizes: h = clamp(0.055 r, 0.025, 2).

Each ray is limited to 360 steps, captured below r = 1, or considered escaped
above r = 65. Budget-exhausted rays contribute no further light. Thin disk
intersections are linearly interpolated when a step crosses the equatorial plane.
The lensing toggle substitutes straight rays for comparison, retaining the
absorbing central sphere and the disk's emission settings.

## Disk

Disk patterns rotate with circular geodesic coordinate frequency
Omega = sqrt(1/(2r^3)). This is a prescribed disk rather than individually integrated
particles. A zero-torque thin-disk-inspired flux profile controls temperature:
F proportional to r^-3 (1 - sqrt(3/r)); temperature is proportional to F^0.25.

An approximate local Doppler and gravitational shift weights intensity by g^3.
The circular local speed is beta = sqrt(1/(2(r-1))). The frequency shift uses the
Euclidean normalized ray direction as an approximation to the emission angle,
and omits the finite observer's common redshift factor. Colors use an artistic
temperature palette rather than a blackbody spectrum. Intersections composite
partially transparent emission to show secondary disk images.

## Limits and Verification

This excludes spin, frame dragging, self-gravity, gas infall, magnetic fields,
fluid dynamics, finite disk thickness, and light travel-time differences in the
animated emission. Numerical errors and aliasing are visible near the photon
ring; this is not a precision research instrument. Animation uses capped frame
time for interactive stability rather than accurate elapsed wall time after stalls.

CPU tests check capture just below and escape just above the critical impact
parameter 3 sqrt(3)/2, weak-field bending near 2/b, mass scales, and orbital
frequency scaling. The CPU reference uses finer steps than the GPU renderer.
GPU capture checks verify scene content and changes, not relativistic accuracy.

## References

- [Schwarzschild Cartesian ray acceleration, MNRAS](https://academic.oup.com/mnras/article/444/3/2470/1063426)
- [Cambridge black hole lecture notes: Schwarzschild geodesics](https://www.damtp.cam.ac.uk/user/hsr1000/black_holes_lectures_2014.pdf)
- [Macroquad material API](https://docs.rs/macroquad/0.4.16/macroquad/material/index.html)
