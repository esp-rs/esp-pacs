#[doc = "Register `TIME_UPDATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIME_UPDATE` writer"]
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
    #[doc = "Bit 27 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_sys_stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_xtl_off(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_sys_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 27 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_sys_stall(&mut self) -> crate::BitWriter<'_, TIME_UPDATE_SPEC> {
        <crate::BitWriter<'_, TIME_UPDATE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_xtl_off(&mut self) -> crate::BitWriter<'_, TIME_UPDATE_SPEC> {
        <crate::BitWriter<'_, TIME_UPDATE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn timer_sys_rst(&mut self) -> crate::BitWriter<'_, TIME_UPDATE_SPEC> {
        <crate::BitWriter<'_, TIME_UPDATE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 31 - Selects the triggering condition for the RTC timer. See details in Table 1-2."]
    #[inline(always)]
    pub fn time_update(&mut self) -> crate::BitWriter<'_, TIME_UPDATE_SPEC> {
        <crate::BitWriter<'_, TIME_UPDATE_SPEC>>::new(self, 31)
    }
}
#[doc = "`TIME_UPDATE` register"]
pub struct TIME_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for TIME_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
