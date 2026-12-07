#[doc = "Register `POWER_WAIT_TIMER2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_WAIT_TIMER2` writer"]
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
    pub fn dg_lp_iso_wait_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn dg_lp_rst_wait_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn dg_hp_iso_wait_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn dg_hp_rst_wait_timer(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn dg_lp_iso_wait_timer(&mut self) -> crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn dg_lp_rst_wait_timer(&mut self) -> crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn dg_hp_iso_wait_timer(&mut self) -> crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn dg_hp_rst_wait_timer(&mut self) -> crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER2_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`POWER_WAIT_TIMER2` register"]
pub struct POWER_WAIT_TIMER2_SPEC;
unsafe impl crate::RegisterSpec for POWER_WAIT_TIMER2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
