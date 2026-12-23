#[doc = "Register `SAR_DAC_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_DAC_CTRL2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "DAC%s scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DAC_SCALE {
    #[doc = "0: No scaling (1x amplitude)."]
    NoScale = 0,
    #[doc = "1: Scale to 1/2 amplitude."]
    Half    = 1,
    #[doc = "2: Scale to 1/4 amplitude."]
    Quarter = 2,
    #[doc = "3: Scale to 1/8 amplitude."]
    Eighth  = 3,
}
impl From<DAC_SCALE> for u8 {
    #[inline(always)]
    fn from(variant: DAC_SCALE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DAC_SCALE {
    type Ux = u8;
}
impl crate::IsEnum for DAC_SCALE {}
impl crate::FieldReader<DAC_SCALE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DAC_SCALE {
        match self.bits {
            0 => DAC_SCALE::NoScale,
            1 => DAC_SCALE::Half,
            2 => DAC_SCALE::Quarter,
            3 => DAC_SCALE::Eighth,
            _ => unreachable!(),
        }
    }
    #[doc = "No scaling (1x amplitude)."]
    #[inline(always)]
    pub fn is_no_scale(&self) -> bool {
        *self == DAC_SCALE::NoScale
    }
    #[doc = "Scale to 1/2 amplitude."]
    #[inline(always)]
    pub fn is_half(&self) -> bool {
        *self == DAC_SCALE::Half
    }
    #[doc = "Scale to 1/4 amplitude."]
    #[inline(always)]
    pub fn is_quarter(&self) -> bool {
        *self == DAC_SCALE::Quarter
    }
    #[doc = "Scale to 1/8 amplitude."]
    #[inline(always)]
    pub fn is_eighth(&self) -> bool {
        *self == DAC_SCALE::Eighth
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DAC_SCALE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No scaling (1x amplitude)."]
    #[inline(always)]
    pub fn no_scale(self) -> &'a mut REG::W {
        self.variant(DAC_SCALE::NoScale)
    }
    #[doc = "Scale to 1/2 amplitude."]
    #[inline(always)]
    pub fn half(self) -> &'a mut REG::W {
        self.variant(DAC_SCALE::Half)
    }
    #[doc = "Scale to 1/4 amplitude."]
    #[inline(always)]
    pub fn quarter(self) -> &'a mut REG::W {
        self.variant(DAC_SCALE::Quarter)
    }
    #[doc = "Scale to 1/8 amplitude."]
    #[inline(always)]
    pub fn eighth(self) -> &'a mut REG::W {
        self.variant(DAC_SCALE::Eighth)
    }
}
#[doc = "Invert DAC%s. 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DAC_INV {
    #[doc = "0: Do not invert any bits."]
    None         = 0,
    #[doc = "1: Invert all bits."]
    All          = 1,
    #[doc = "2: Invert MSB only."]
    Msb          = 2,
    #[doc = "3: Invert all bits except MSB."]
    AllExceptMsb = 3,
}
impl From<DAC_INV> for u8 {
    #[inline(always)]
    fn from(variant: DAC_INV) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DAC_INV {
    type Ux = u8;
}
impl crate::IsEnum for DAC_INV {}
impl crate::FieldReader<DAC_INV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DAC_INV {
        match self.bits {
            0 => DAC_INV::None,
            1 => DAC_INV::All,
            2 => DAC_INV::Msb,
            3 => DAC_INV::AllExceptMsb,
            _ => unreachable!(),
        }
    }
    #[doc = "Do not invert any bits."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == DAC_INV::None
    }
    #[doc = "Invert all bits."]
    #[inline(always)]
    pub fn is_all(&self) -> bool {
        *self == DAC_INV::All
    }
    #[doc = "Invert MSB only."]
    #[inline(always)]
    pub fn is_msb(&self) -> bool {
        *self == DAC_INV::Msb
    }
    #[doc = "Invert all bits except MSB."]
    #[inline(always)]
    pub fn is_all_except_msb(&self) -> bool {
        *self == DAC_INV::AllExceptMsb
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DAC_INV, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Do not invert any bits."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(DAC_INV::None)
    }
    #[doc = "Invert all bits."]
    #[inline(always)]
    pub fn all(self) -> &'a mut REG::W {
        self.variant(DAC_INV::All)
    }
    #[doc = "Invert MSB only."]
    #[inline(always)]
    pub fn msb(self) -> &'a mut REG::W {
        self.variant(DAC_INV::Msb)
    }
    #[doc = "Invert all bits except MSB."]
    #[inline(always)]
    pub fn all_except_msb(self) -> &'a mut REG::W {
        self.variant(DAC_INV::AllExceptMsb)
    }
}
#[doc = "1: to select CW generator as source to PDAC%s_DAC\\[7:0\\] 0: to select register reg_pdac%s_dac\\[7:0\\] as source to PDAC%s_DAC\\[7:0\\]\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DAC_CW_EN {
    #[doc = "0: Select RTCIO_PDACn_DAC register as DAC data source."]
    Register    = 0,
    #[doc = "1: Select cosine wave generator as DAC data source."]
    CwGenerator = 1,
}
impl From<DAC_CW_EN> for bool {
    #[inline(always)]
    fn from(variant: DAC_CW_EN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DAC_CW_EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DAC_CW_EN {
        match self.bits {
            false => DAC_CW_EN::Register,
            true => DAC_CW_EN::CwGenerator,
        }
    }
    #[doc = "Select RTCIO_PDACn_DAC register as DAC data source."]
    #[inline(always)]
    pub fn is_register(&self) -> bool {
        *self == DAC_CW_EN::Register
    }
    #[doc = "Select cosine wave generator as DAC data source."]
    #[inline(always)]
    pub fn is_cw_generator(&self) -> bool {
        *self == DAC_CW_EN::CwGenerator
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DAC_CW_EN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select RTCIO_PDACn_DAC register as DAC data source."]
    #[inline(always)]
    pub fn register(self) -> &'a mut REG::W {
        self.variant(DAC_CW_EN::Register)
    }
    #[doc = "Select cosine wave generator as DAC data source."]
    #[inline(always)]
    pub fn cw_generator(self) -> &'a mut REG::W {
        self.variant(DAC_CW_EN::CwGenerator)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_DC1` field.</div>"]
    #[inline(always)]
    pub fn dac_dc(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 8)) & 0xff) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[inline(always)]
    pub fn dac_dc_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 8, 0xff, 2)
    }
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_SCALE1` field.</div>"]
    #[inline(always)]
    pub fn dac_scale(&self, n: u8) -> crate::FieldReader<DAC_SCALE> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<DAC_SCALE>>::new(((self.bits >> (n * 2 + 16)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[inline(always)]
    pub fn dac_scale_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<DAC_SCALE>> {
        crate::FieldArrayIter::new(self.bits, 16, 2, 3, 2)
    }
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_INV1` field.</div>"]
    #[inline(always)]
    pub fn dac_inv(&self, n: u8) -> crate::FieldReader<DAC_INV> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<DAC_INV>>::new(((self.bits >> (n * 2 + 20)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[inline(always)]
    pub fn dac_inv_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<DAC_INV>> {
        crate::FieldArrayIter::new(self.bits, 20, 2, 3, 2)
    }
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_CW_EN1` field.</div>"]
    #[inline(always)]
    pub fn dac_cw_en(&self, n: u8) -> crate::BitReader<DAC_CW_EN> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader<DAC_CW_EN>>::new(((self.bits >> (n + 24)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[inline(always)]
    pub fn dac_cw_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader<DAC_CW_EN>> {
        crate::FieldArrayIter::new(self.bits, 24, 1, 1, 2)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_DC1` field.</div>"]
    #[inline(always)]
    pub fn dac_dc(&mut self, n: u8) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 8> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 8>>::new(self, n * 8)
    }
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_SCALE1` field.</div>"]
    #[inline(always)]
    pub fn dac_scale(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2, DAC_SCALE, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2, DAC_SCALE, crate::Safe>>::new(
            self,
            n * 2 + 16,
        )
    }
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_INV1` field.</div>"]
    #[inline(always)]
    pub fn dac_inv(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2, DAC_INV, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2, DAC_INV, crate::Safe>>::new(self, n * 2 + 20)
    }
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_CW_EN1` field.</div>"]
    #[inline(always)]
    pub fn dac_cw_en(&mut self, n: u8) -> crate::BitWriter<'_, SAR_DAC_CTRL2_SPEC, DAC_CW_EN> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, SAR_DAC_CTRL2_SPEC, DAC_CW_EN>>::new(self, n + 24)
    }
}
#[doc = "`SAR_DAC_CTRL2` register"]
pub struct SAR_DAC_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_DAC_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0300_0000;
}
