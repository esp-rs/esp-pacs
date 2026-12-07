#[doc = "Register `CCM_COEF3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CCM_COEF3` writer"]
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
    #[doc = "Bits 0:12 - this field configures the color correction matrix coefficient"]
    #[inline(always)]
    pub fn ccm_gg(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 13:25 - this field configures the color correction matrix coefficient"]
    #[inline(always)]
    pub fn ccm_gb(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:12 - this field configures the color correction matrix coefficient"]
    #[inline(always)]
    pub fn ccm_gg(&mut self) -> crate::FieldWriter<'_, CCM_COEF3_SPEC, 13, u16> {
        <crate::FieldWriter<'_, CCM_COEF3_SPEC, 13, u16>>::new(self, 0)
    }
    #[doc = "Bits 13:25 - this field configures the color correction matrix coefficient"]
    #[inline(always)]
    pub fn ccm_gb(&mut self) -> crate::FieldWriter<'_, CCM_COEF3_SPEC, 13, u16> {
        <crate::FieldWriter<'_, CCM_COEF3_SPEC, 13, u16>>::new(self, 13)
    }
}
#[doc = "`CCM_COEF3` register"]
pub struct CCM_COEF3_SPEC;
unsafe impl crate::RegisterSpec for CCM_COEF3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
