#[doc = "Register `SLP_WAKEUP_CNTL5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL5` writer"]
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
    #[doc = "Bits 0:19 - need_des"]
    #[inline(always)]
    pub fn modem_wait_target(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bits 22:23 - need_des"]
    #[inline(always)]
    pub fn lp_ana_wait_target_expand(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn lp_ana_wait_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - need_des"]
    #[inline(always)]
    pub fn modem_wait_target(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 20, u32> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bits 22:23 - need_des"]
    #[inline(always)]
    pub fn lp_ana_wait_target_expand(
        &mut self,
    ) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 2> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn lp_ana_wait_target(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 8> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL5_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`SLP_WAKEUP_CNTL5` register"]
pub struct SLP_WAKEUP_CNTL5_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100_0080;
}
