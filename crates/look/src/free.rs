//! The free value: what a style key holds when it is not a named step
//! (docs/architecture/UI_ENGINE.md, point 5). A string is a step, an object is
//! a free value, known by its own key. It is numbers from closed sets, never a
//! piece of CSS. No style key takes one yet; when one does, this release only
//! reads it. Its written forms are listed in `karb-server`'s `names_list.rs`.

use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// A number held as a whole count of `1/S`, so a value is `Copy` and `Eq` and
/// has one written form. More decimals than `S` holds are refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed<const S: i32>(pub i32);

impl<const S: i32> Fixed<S> {
    pub fn get(self) -> f64 {
        f64::from(self.0) / f64::from(S)
    }

    fn within(self, min: i32, max: i32) -> bool {
        (min * S..=max * S).contains(&self.0)
    }
}

impl<const S: i32> Serialize for Fixed<S> {
    fn serialize<Z: Serializer>(&self, z: Z) -> Result<Z::Ok, Z::Error> {
        if self.0 % S == 0 {
            z.serialize_i32(self.0 / S)
        } else {
            z.serialize_f64(self.get())
        }
    }
}

impl<'de, const S: i32> Deserialize<'de> for Fixed<S> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let n = f64::deserialize(d)?;
        let parts = n * f64::from(S);
        if !parts.is_finite() || parts.abs() > 1e9 || (parts - parts.round()).abs() > 1e-8 {
            return Err(D::Error::custom(format!("{n}: at most 1/{S} steps")));
        }
        Ok(Fixed(parts.round() as i32))
    }
}

/// Lengths, angles and a colour's hue: hundredths.
pub type Hundredths = Fixed<100>;
/// A colour's opacity: thousandths (hundredths lose 155 of its 256 values).
pub type Thousandths = Fixed<1000>;
/// A colour's lightness and chroma: hundred-thousandths, so a hex colour comes
/// back as it was. With ten-thousandths one in 1,200 did not.
pub type HundredThousandths = Fixed<100000>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    #[serde(rename = "px")]
    Px,
    #[serde(rename = "rem")]
    Rem,
    #[serde(rename = "%")]
    Percent,
    #[serde(rename = "vw")]
    Vw,
    #[serde(rename = "svh")]
    Svh,
    #[serde(rename = "ch")]
    Ch,
}

impl Unit {
    /// The widest a length in this unit may be, either way. A key sets its own
    /// closer floor and ceiling.
    const fn most(self) -> i32 {
        match self {
            Unit::Px => 2000,
            Unit::Rem => 125,
            Unit::Percent | Unit::Vw | Unit::Svh | Unit::Ch => 100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Len {
    pub len: Hundredths,
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Angle {
    pub deg: Hundredths,
}

/// A colour of the site's theme, which follows the look and the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[serde(rename = "surface.page")]
    SurfacePage,
    #[serde(rename = "surface.raised")]
    SurfaceRaised,
    #[serde(rename = "surface.sunken")]
    SurfaceSunken,
    #[serde(rename = "surface.inverse")]
    SurfaceInverse,
    #[serde(rename = "text.default")]
    TextDefault,
    #[serde(rename = "text.muted")]
    TextMuted,
    #[serde(rename = "text.brand")]
    TextBrand,
    #[serde(rename = "accent.default")]
    AccentDefault,
}

/// A colour in OKLCH. It stands only inside `light` and `dark`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Lch {
    pub l: HundredThousandths,
    pub c: HundredThousandths,
    pub h: Hundredths,
    pub a: Thousandths,
}

/// A free colour: one per mode, both required until Rust makes dark from light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Paint {
    pub light: Lch,
    pub dark: Lch,
}

/// A colour: `{"role": ..}`, or a free one, `{"light": .., "dark": ..}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Colour {
    Role { role: Role },
    Paint(Paint),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GradientKind {
    Linear,
    Radial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Stop {
    pub color: Colour,
    /// Where it stands, 0 to 100 per cent.
    pub at: Hundredths,
}

/// Two to five stops; the unused places are `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stops(pub [Option<Stop>; 5]);

impl Serialize for Stops {
    fn serialize<Z: Serializer>(&self, z: Z) -> Result<Z::Ok, Z::Error> {
        z.collect_seq(self.0.iter().flatten())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Gradient {
    pub kind: GradientKind,
    /// A linear one has an angle, a radial one has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<Angle>,
    pub stops: Stops,
}

// A gradient's five stops make it large; boxing would cost `Copy`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Free {
    Len(Len),
    Angle(Angle),
    Colour(Colour),
    Gradient(Gradient),
}

/// A style key that takes a named step or a free value.
// A gradient's five stops make it large; boxing would cost `Copy`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum StepOr<T> {
    Step(T),
    Free(Free),
}

// ---------------------------------------------------------------- reading

fn exact<T: DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}

/// A key that is there holds a value: `null` would be a second written form.
fn some<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

fn len(v: Value) -> Result<Len, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Raw {
        len: Hundredths,
        unit: Unit,
    }
    let Raw { len, unit } = exact(v)?;
    if !len.within(-unit.most(), unit.most()) {
        return Err(format!("a length is at most {}", unit.most()));
    }
    Ok(Len { len, unit })
}

fn angle(v: Value) -> Result<Angle, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Raw {
        deg: Hundredths,
    }
    let Raw { deg } = exact(v)?;
    if !deg.within(-360, 360) {
        return Err("an angle is -360 to 360".into());
    }
    Ok(Angle { deg })
}

fn lch(v: Value) -> Result<Lch, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Raw {
        l: HundredThousandths,
        c: HundredThousandths,
        h: Hundredths,
        a: Thousandths,
    }
    let Raw { l, c, h, a } = exact(v)?;
    // OKLCH chroma does not pass 0.4 inside any screen's colours.
    let chroma = (0..=40000).contains(&c.0);
    // 360 is 0 written a second way.
    let hue = (0..36000).contains(&h.0);
    if !(l.within(0, 1) && chroma && hue && a.within(0, 1)) {
        return Err("l and a are 0 to 1, c 0 to 0.4, h 0 to under 360".into());
    }
    Ok(Lch { l, c, h, a })
}

fn colour(v: Value) -> Result<Colour, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Named {
        role: Role,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Both {
        light: Lch,
        dark: Lch,
    }
    if v.get("role").is_some() {
        return exact::<Named>(v).map(|n| Colour::Role { role: n.role });
    }
    let Both { light, dark } = exact(v)?;
    Ok(Colour::Paint(Paint { light, dark }))
}

fn gradient(v: Value) -> Result<Gradient, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Raw {
        kind: GradientKind,
        #[serde(default, deserialize_with = "some")]
        angle: Option<Angle>,
        stops: Vec<Stop>,
    }
    let Raw { kind, angle, stops } = exact(v)?;
    if angle.is_some() != (kind == GradientKind::Linear) {
        return Err("a linear gradient has an angle, a radial one none".into());
    }
    let ordered = stops.windows(2).all(|w| w[0].at <= w[1].at);
    if !(2..=5).contains(&stops.len()) || !ordered || !stops.iter().all(|s| s.at.within(0, 100)) {
        return Err("two to five stops, at 0 to 100, in order".into());
    }
    let mut held = [None; 5];
    for (place, stop) in held.iter_mut().zip(stops) {
        *place = Some(stop);
    }
    Ok(Gradient {
        kind,
        angle,
        stops: Stops(held),
    })
}

fn free(v: Value) -> Result<Free, String> {
    let has = |k: &str| v.get(k).is_some();
    // Each reader refuses every key that is not its own, `base`, `tablet` and
    // `desktop` among them.
    if has("len") {
        len(v).map(Free::Len)
    } else if has("deg") {
        angle(v).map(Free::Angle)
    } else if has("role") || has("light") || has("dark") {
        colour(v).map(Free::Colour)
    } else if has("kind") {
        gradient(v).map(Free::Gradient)
    } else {
        Err("a free value has len, deg, role, light with dark, or kind".into())
    }
}

macro_rules! read_by {
    ($($t:ty: $f:ident),*) => {$(
        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                $f(Value::deserialize(d)?).map_err(D::Error::custom)
            }
        }
    )*};
}

read_by!(Angle: angle, Lch: lch, Colour: colour, Free: free);

impl<'de> Deserialize<'de> for Stop {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            color: Colour,
            at: Hundredths,
        }
        let Raw { color, at } = Raw::deserialize(d)?;
        Ok(Stop { color, at })
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for StepOr<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        if v.is_string() {
            exact(v).map(StepOr::Step)
        } else {
            free(v).map(StepOr::Free)
        }
        .map_err(D::Error::custom)
    }
}
