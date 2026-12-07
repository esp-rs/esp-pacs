#[doc = "Register `FILTER3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER3` writer"]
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
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn touch_benchmark_sw(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 17:18 - Reserved"]
    #[inline(always)]
    pub fn touch_update_benchmark_freq_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:22 - Reserved"]
    #[inline(always)]
    pub fn touch_update_benchmark_pad_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn touch_benchmark_sw(&mut self) -> crate::FieldWriter<'_, FILTER3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, FILTER3_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn touch_update_benchmark_sw(&mut self) -> crate::BitWriter<'_, FILTER3_SPEC> {
        <crate::BitWriter<'_, FILTER3_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Reserved"]
    #[inline(always)]
    pub fn touch_update_benchmark_freq_sel(&mut self) -> crate::FieldWriter<'_, FILTER3_SPEC, 2> {
        <crate::FieldWriter<'_, FILTER3_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bits 19:22 - Reserved"]
    #[inline(always)]
    pub fn touch_update_benchmark_pad_sel(&mut self) -> crate::FieldWriter<'_, FILTER3_SPEC, 4> {
        <crate::FieldWriter<'_, FILTER3_SPEC, 4>>::new(self, 19)
    }
}
#[doc = "`FILTER3` register"]
pub struct FILTER3_SPEC;
unsafe impl crate::RegisterSpec for FILTER3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007e_0000;
}
