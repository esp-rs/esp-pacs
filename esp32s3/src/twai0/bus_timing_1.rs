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
    pub fn time_samp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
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
    pub fn time_samp(&mut self) -> crate::BitWriter<'_, BUS_TIMING_1_SPEC> {
        <crate::BitWriter<'_, BUS_TIMING_1_SPEC>>::new(self, 7)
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
