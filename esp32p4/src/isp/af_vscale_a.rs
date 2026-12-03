#[doc = "Register `AF_VSCALE_A` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AF_VSCALE_A` writer"]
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
    #[doc = "Bits 0:11 - this field configures right coordinate of focus window a, must <= hnum-2"]
    #[inline(always)]
    pub fn af_bpoint_a(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures bottom coordinate of focus window a, must <= hnum-2"]
    #[inline(always)]
    pub fn af_tpoint_a(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - this field configures right coordinate of focus window a, must <= hnum-2"]
    #[inline(always)]
    pub fn af_bpoint_a(&mut self) -> crate::FieldWriter<'_, AF_VSCALE_A_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AF_VSCALE_A_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures bottom coordinate of focus window a, must <= hnum-2"]
    #[inline(always)]
    pub fn af_tpoint_a(&mut self) -> crate::FieldWriter<'_, AF_VSCALE_A_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AF_VSCALE_A_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`AF_VSCALE_A` register"]
pub struct AF_VSCALE_A_SPEC;
unsafe impl crate::RegisterSpec for AF_VSCALE_A_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0080;
}
