#[doc = "Register `LP_AONCLKRST_SOSC_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_SOSC_CNTL` writer"]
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
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_sosc_dfreq(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_sosc_dfreq(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_SOSC_CNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, LP_AONCLKRST_SOSC_CNTL_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`LP_AONCLKRST_SOSC_CNTL` register"]
pub struct LP_AONCLKRST_SOSC_CNTL_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_SOSC_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2b00_0000;
}
