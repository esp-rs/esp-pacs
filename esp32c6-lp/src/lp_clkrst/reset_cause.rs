#[doc = "Register `RESET_CAUSE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESET_CAUSE` writer"]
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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn core0_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn core0_reset_cause_clr(&mut self) -> crate::BitWriter<'_, RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, RESET_CAUSE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn core0_reset_flag_set(&mut self) -> crate::BitWriter<'_, RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, RESET_CAUSE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn core0_reset_flag_clr(&mut self) -> crate::BitWriter<'_, RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, RESET_CAUSE_SPEC>>::new(self, 31)
    }
}
#[doc = "`RESET_CAUSE` register"]
pub struct RESET_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for RESET_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
