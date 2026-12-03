#[doc = "Register `POWER_CK_WAIT_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_CK_WAIT_CNTL` writer"]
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
    pub fn pmu_wait_xtl_stable(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn pmu_wait_pll_stable(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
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
    pub fn pmu_wait_xtl_stable(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_CK_WAIT_CNTL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, POWER_CK_WAIT_CNTL_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn pmu_wait_pll_stable(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_CK_WAIT_CNTL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, POWER_CK_WAIT_CNTL_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`POWER_CK_WAIT_CNTL` register"]
pub struct POWER_CK_WAIT_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_CK_WAIT_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100_0100;
}
