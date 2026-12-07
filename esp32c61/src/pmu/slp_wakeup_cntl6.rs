#[doc = "Register `SLP_WAKEUP_CNTL6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL6` writer"]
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
    pub fn soc_wakeup_wait(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn soc_wakeup_wait_cfg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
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
    pub fn soc_wakeup_wait(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL6_SPEC, 20, u32> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL6_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn soc_wakeup_wait_cfg(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL6_SPEC, 2> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL6_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`SLP_WAKEUP_CNTL6` register"]
pub struct SLP_WAKEUP_CNTL6_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
