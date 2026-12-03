#[doc = "Register `AHB_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_CONFIG` writer"]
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
    #[doc = "Bits 0:2 - Configures the AHB burst mode. \\\\0: SIGNLE \\\\1: INCR(length not defined) \\\\2:INCR4 \\\\4:INCR8 \\\\Others:Invalid"]
    #[inline(always)]
    pub fn hburst(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Configures the maximum burst length for INCR mode"]
    #[inline(always)]
    pub fn max_incr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the AHB burst mode. \\\\0: SIGNLE \\\\1: INCR(length not defined) \\\\2:INCR4 \\\\4:INCR8 \\\\Others:Invalid"]
    #[inline(always)]
    pub fn hburst(&mut self) -> crate::FieldWriter<'_, AHB_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, AHB_CONFIG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Configures the maximum burst length for INCR mode"]
    #[inline(always)]
    pub fn max_incr(&mut self) -> crate::FieldWriter<'_, AHB_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, AHB_CONFIG_SPEC, 3>>::new(self, 3)
    }
}
#[doc = "`AHB_CONFIG` register"]
pub struct AHB_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for AHB_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
