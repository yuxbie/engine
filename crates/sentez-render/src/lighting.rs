//! Render inputs from the same reflected properties as Studio and Luau.
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId};

#[derive(Clone, Debug, Default)]
pub struct Lighting {
    pub exposure: Option<f32>,
    pub softness: Option<f32>,
    pub ambient: Option<[f32; 3]>,
    pub outdoor: Option<[f32; 3]>,
    pub fog: Option<[f32; 3]>,
    pub range: Option<[f32; 2]>,
    pub air: Option<[f32; 2]>,
    pub bloom: Option<[f32; 3]>,
    pub correction: Option<[f32; 3]>,
    pub tint: Option<[f32; 3]>,
    pub dof: Option<[f32; 4]>,
    pub rays: Option<[f32; 2]>,
    pub shadows: Option<bool>,
}
impl Lighting {
    pub fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        for a in [
            self.ambient,
            self.outdoor,
            self.fog,
            self.bloom,
            self.correction,
            self.tint,
        ] {
            a.map(|v| v.map(f32::to_bits)).hash(h);
        }
        for a in [self.range, self.air, self.rays] {
            a.map(|v| v.map(f32::to_bits)).hash(h);
        }
        self.dof.map(|v| v.map(f32::to_bits)).hash(h);
        self.shadows.hash(h);
        self.exposure.map(f32::to_bits).hash(h);
        self.softness.map(f32::to_bits).hash(h);
    }
}
pub fn read(dm: &DataModel) -> Lighting {
    let Some(l) = dm.find_service(n::Lighting) else {
        return Lighting::default();
    };
    let number = |id: InstanceId, name: &str| {
        dm.property(id, name)?
            .as_f64()
            .filter(|x| x.is_finite())
            .map(|x| x as f32)
    };
    let color = |id, name: &str| {
        let c = dm.property(id, name)?.as_color3()?;
        Some([c.r, c.g, c.b].map(|v| v.clamp(0., 1.).powf(2.2)))
    };
    let effect = |name: &str| dm.find_first_child_which_is_a(l, name, false);
    let enabled = |id| {
        dm.property(id, n::Enabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    };
    let fields = |class: &str, props: [&str; 3]| {
        let id = effect(class)?;
        if !enabled(id) {
            return Some([0.; 3]);
        }
        Some([
            number(id, props[0])?,
            number(id, props[1])?,
            number(id, props[2])?,
        ])
    };
    let cc = effect(n::ColorCorrectionEffect).filter(|&id| enabled(id));
    Lighting {
        exposure: number(l, n::ExposureCompensation),
        softness: number(l, n::ShadowSoftness),
        ambient: color(l, n::Ambient),
        outdoor: color(l, n::OutdoorAmbient),
        shadows: dm.property(l, n::GlobalShadows).and_then(|x| x.as_bool()),
        fog: color(l, n::FogColor),
        range: number(l, n::FogStart)
            .zip(number(l, n::FogEnd))
            .map(|(a, b)| [a, b]),
        air: effect(n::Atmosphere)
            .and_then(|id| Some([number(id, n::Density)?, number(id, n::Offset)?])),
        bloom: fields(n::BloomEffect, [n::Intensity, n::Size, n::Threshold]),
        correction: fields(
            n::ColorCorrectionEffect,
            [n::Brightness, n::Contrast, n::Saturation],
        ),
        tint: cc.and_then(|id| color(id, n::TintColor)),
        rays: effect(n::SunRaysEffect)
            .filter(|&id| enabled(id))
            .and_then(|id| Some([number(id, n::Intensity)?, number(id, n::Spread)?])),
        dof: effect(n::DepthOfFieldEffect)
            .filter(|&id| enabled(id))
            .and_then(|id| {
                Some([
                    number(id, n::FocusDistance)?,
                    number(id, n::InFocusRadius)?,
                    number(id, n::NearIntensity)?,
                    number(id, n::FarIntensity)?,
                ])
            }),
    }
}
#[test]
fn reflected_light_and_effect_state() {
    use sentez_types::Variant;
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let l = dm.get_service(n::Lighting).unwrap();
    dm.set_property(l, n::ExposureCompensation, Variant::Float(1.))
        .unwrap();
    let b = dm.create(n::BloomEffect).unwrap();
    dm.set_parent(b, Some(l)).unwrap();
    dm.set_property(b, n::Enabled, Variant::Bool(false))
        .unwrap();
    let light = read(&dm);
    assert_eq!(light.exposure, Some(1.));
    assert_eq!(light.bloom, Some([0.; 3]));
}
