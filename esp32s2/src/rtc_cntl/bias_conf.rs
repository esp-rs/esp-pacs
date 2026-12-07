#[doc = "Register `BIAS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BIAS_CONF` writer"]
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
    #[doc = "Bit 10 - open bias buf when system in active"]
    #[inline(always)]
    pub fn bias_buf_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - open bias buf when rtc in wakeup"]
    #[inline(always)]
    pub fn bias_buf_wake(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - open bias buf when rtc in deep sleep"]
    #[inline(always)]
    pub fn bias_buf_deep_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - open bias buf when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_buf_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - xpd cur when rtc in sleep_state"]
    #[inline(always)]
    pub fn pd_cur_deep_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - xpd cur when rtc in monitor state"]
    #[inline(always)]
    pub fn pd_cur_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - bias_sleep when rtc in sleep_state"]
    #[inline(always)]
    pub fn bias_sleep_deep_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - bias_sleep when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_sleep_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:21 - DBG_ATTEN when rtc in sleep state"]
    #[inline(always)]
    pub fn dbg_atten_deep_slp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:25 - DBG_ATTEN when rtc in monitor state"]
    #[inline(always)]
    pub fn dbg_atten_monitor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 26 - ENB_SCK_XTAL"]
    #[inline(always)]
    pub fn enb_sck_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - INC_HEARTBEAT_REFRESH"]
    #[inline(always)]
    pub fn inc_heartbeat_refresh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - DEC_HEARTBEAT_PERIOD"]
    #[inline(always)]
    pub fn dec_heartbeat_period(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - INC_HEARTBEAT_PERIOD"]
    #[inline(always)]
    pub fn inc_heartbeat_period(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - DEC_HEARTBEAT_WIDTH"]
    #[inline(always)]
    pub fn dec_heartbeat_width(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rst_bias_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 10 - open bias buf when system in active"]
    #[inline(always)]
    pub fn bias_buf_idle(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - open bias buf when rtc in wakeup"]
    #[inline(always)]
    pub fn bias_buf_wake(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - open bias buf when rtc in deep sleep"]
    #[inline(always)]
    pub fn bias_buf_deep_slp(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - open bias buf when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_buf_monitor(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - xpd cur when rtc in sleep_state"]
    #[inline(always)]
    pub fn pd_cur_deep_slp(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - xpd cur when rtc in monitor state"]
    #[inline(always)]
    pub fn pd_cur_monitor(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - bias_sleep when rtc in sleep_state"]
    #[inline(always)]
    pub fn bias_sleep_deep_slp(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - bias_sleep when rtc in monitor state"]
    #[inline(always)]
    pub fn bias_sleep_monitor(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:21 - DBG_ATTEN when rtc in sleep state"]
    #[inline(always)]
    pub fn dbg_atten_deep_slp(&mut self) -> crate::FieldWriter<'_, BIAS_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, BIAS_CONF_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bits 22:25 - DBG_ATTEN when rtc in monitor state"]
    #[inline(always)]
    pub fn dbg_atten_monitor(&mut self) -> crate::FieldWriter<'_, BIAS_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, BIAS_CONF_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bit 26 - ENB_SCK_XTAL"]
    #[inline(always)]
    pub fn enb_sck_xtal(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - INC_HEARTBEAT_REFRESH"]
    #[inline(always)]
    pub fn inc_heartbeat_refresh(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - DEC_HEARTBEAT_PERIOD"]
    #[inline(always)]
    pub fn dec_heartbeat_period(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - INC_HEARTBEAT_PERIOD"]
    #[inline(always)]
    pub fn inc_heartbeat_period(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - DEC_HEARTBEAT_WIDTH"]
    #[inline(always)]
    pub fn dec_heartbeat_width(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rst_bias_i2c(&mut self) -> crate::BitWriter<'_, BIAS_CONF_SPEC> {
        <crate::BitWriter<'_, BIAS_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`BIAS_CONF` register"]
pub struct BIAS_CONF_SPEC;
unsafe impl crate::RegisterSpec for BIAS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0800;
}
