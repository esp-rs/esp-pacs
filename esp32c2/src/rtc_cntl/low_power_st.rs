#[doc = "Register `LOW_POWER_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOW_POWER_ST` writer"]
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
    #[doc = "Bit 8 - digital wrap power down"]
    #[inline(always)]
    pub fn xpd_dig(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - touch should start to work"]
    #[inline(always)]
    pub fn touch_state_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - touch is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn touch_state_switch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - touch is in sleep state"]
    #[inline(always)]
    pub fn touch_state_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - touch is done"]
    #[inline(always)]
    pub fn touch_state_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - ulp/cocpu should start to work"]
    #[inline(always)]
    pub fn cocpu_state_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - ulp/cocpu is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn cocpu_state_switch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - ulp/cocpu is in sleep state"]
    #[inline(always)]
    pub fn cocpu_state_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - ulp/cocpu is done"]
    #[inline(always)]
    pub fn cocpu_state_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - no use any more"]
    #[inline(always)]
    pub fn main_state_xtal_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - rtc main state machine is in states that pll should be running"]
    #[inline(always)]
    pub fn main_state_pll_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - rtc is ready to receive wake up trigger from wake up source"]
    #[inline(always)]
    pub fn rdy_for_wakeup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - rtc main state machine has been waited for some cycles"]
    #[inline(always)]
    pub fn main_state_wait_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - rtc main state machine is in the states of wakeup process"]
    #[inline(always)]
    pub fn in_wakeup_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - rtc main state machine is in the states of low power"]
    #[inline(always)]
    pub fn in_low_power_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - rtc main state machine is in wait 8m state"]
    #[inline(always)]
    pub fn main_state_in_wait_8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - rtc main state machine is in wait pll state"]
    #[inline(always)]
    pub fn main_state_in_wait_pll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - rtc main state machine is in wait xtal state"]
    #[inline(always)]
    pub fn main_state_in_wait_xtl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - rtc main state machine is in sleep state"]
    #[inline(always)]
    pub fn main_state_in_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - rtc main state machine is in idle state"]
    #[inline(always)]
    pub fn main_state_in_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31 - rtc main state machine status"]
    #[inline(always)]
    pub fn main_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - digital wrap power down"]
    #[inline(always)]
    pub fn xpd_dig(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - touch should start to work"]
    #[inline(always)]
    pub fn touch_state_start(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - touch is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn touch_state_switch(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - touch is in sleep state"]
    #[inline(always)]
    pub fn touch_state_slp(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - touch is done"]
    #[inline(always)]
    pub fn touch_state_done(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - ulp/cocpu should start to work"]
    #[inline(always)]
    pub fn cocpu_state_start(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - ulp/cocpu is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn cocpu_state_switch(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - ulp/cocpu is in sleep state"]
    #[inline(always)]
    pub fn cocpu_state_slp(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - ulp/cocpu is done"]
    #[inline(always)]
    pub fn cocpu_state_done(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - no use any more"]
    #[inline(always)]
    pub fn main_state_xtal_iso(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - rtc main state machine is in states that pll should be running"]
    #[inline(always)]
    pub fn main_state_pll_on(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - rtc is ready to receive wake up trigger from wake up source"]
    #[inline(always)]
    pub fn rdy_for_wakeup(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - rtc main state machine has been waited for some cycles"]
    #[inline(always)]
    pub fn main_state_wait_end(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - rtc main state machine is in the states of wakeup process"]
    #[inline(always)]
    pub fn in_wakeup_state(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - rtc main state machine is in the states of low power"]
    #[inline(always)]
    pub fn in_low_power_state(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - rtc main state machine is in wait 8m state"]
    #[inline(always)]
    pub fn main_state_in_wait_8m(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - rtc main state machine is in wait pll state"]
    #[inline(always)]
    pub fn main_state_in_wait_pll(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - rtc main state machine is in wait xtal state"]
    #[inline(always)]
    pub fn main_state_in_wait_xtl(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - rtc main state machine is in sleep state"]
    #[inline(always)]
    pub fn main_state_in_slp(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - rtc main state machine is in idle state"]
    #[inline(always)]
    pub fn main_state_in_idle(&mut self) -> crate::BitWriter<'_, LOW_POWER_ST_SPEC> {
        <crate::BitWriter<'_, LOW_POWER_ST_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:31 - rtc main state machine status"]
    #[inline(always)]
    pub fn main_state(&mut self) -> crate::FieldWriter<'_, LOW_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, LOW_POWER_ST_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`LOW_POWER_ST` register"]
pub struct LOW_POWER_ST_SPEC;
unsafe impl crate::RegisterSpec for LOW_POWER_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
