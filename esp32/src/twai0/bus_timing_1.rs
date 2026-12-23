#[doc = "Register `BUS_TIMING_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUS_TIMING_1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TIME_SAMP {
    #[doc = "0: Sample bus once per bit."]
    Single = 0,
    #[doc = "1: Sample bus three times per bit."]
    Triple = 1,
}
impl From<TIME_SAMP> for bool {
    #[inline(always)]
    fn from(variant: TIME_SAMP) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TIME_SAMP> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TIME_SAMP {
        match self.bits {
            false => TIME_SAMP::Single,
            true => TIME_SAMP::Triple,
        }
    }
    #[doc = "Sample bus once per bit."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == TIME_SAMP::Single
    }
    #[doc = "Sample bus three times per bit."]
    #[inline(always)]
    pub fn is_triple(&self) -> bool {
        *self == TIME_SAMP::Triple
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TIME_SAMP>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Sample bus once per bit."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(TIME_SAMP::Single)
    }
    #[doc = "Sample bus three times per bit."]
    #[inline(always)]
    pub fn triple(self) -> &'a mut REG::W {
        self.variant(TIME_SAMP::Triple)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - The width of PBS1."]
    #[inline(always)]
    pub fn time_seg1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - The width of PBS2."]
    #[inline(always)]
    pub fn time_seg2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
    #[inline(always)]
    pub fn time_samp(&self) -> crate::BitReader<TIME_SAMP> {
        <crate::BitReader<TIME_SAMP>>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - The width of PBS1."]
    #[inline(always)]
    pub fn time_seg1(&mut self) -> crate::FieldWriter<'_, BUS_TIMING_1_SPEC, 4> {
        <crate::FieldWriter<'_, BUS_TIMING_1_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:6 - The width of PBS2."]
    #[inline(always)]
    pub fn time_seg2(&mut self) -> crate::FieldWriter<'_, BUS_TIMING_1_SPEC, 3> {
        <crate::FieldWriter<'_, BUS_TIMING_1_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7 - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
    #[inline(always)]
    pub fn time_samp(&mut self) -> crate::BitWriter<'_, BUS_TIMING_1_SPEC, TIME_SAMP> {
        <crate::BitWriter<'_, BUS_TIMING_1_SPEC, TIME_SAMP>>::new(self, 7)
    }
}
#[doc = "`BUS_TIMING_1` register"]
pub struct BUS_TIMING_1_SPEC;
unsafe impl crate::RegisterSpec for BUS_TIMING_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
