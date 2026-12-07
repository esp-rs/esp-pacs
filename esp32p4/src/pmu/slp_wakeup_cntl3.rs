#[doc = "Register `SLP_WAKEUP_CNTL3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL3` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_min_slp_val(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn hp_min_slp_val(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn sleep_prt_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_min_slp_val(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 8> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn hp_min_slp_val(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 8> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn sleep_prt_sel(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 2> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL3_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`SLP_WAKEUP_CNTL3` register"]
pub struct SLP_WAKEUP_CNTL3_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
