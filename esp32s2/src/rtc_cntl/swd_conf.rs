#[doc = "Register `SWD_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWD_CONF` writer"]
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
    #[doc = "Bit 0 - Indicates the super watchdog reset flag."]
    #[inline(always)]
    pub fn swd_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Receiving this interrupt leads to feeding the super watchdog via SW."]
    #[inline(always)]
    pub fn swd_feed_int(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 18:27 - Adjusts the signal width sent to the super watchdog."]
    #[inline(always)]
    pub fn swd_signal_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - Set this bit to disable super watchdog."]
    #[inline(always)]
    pub fn swd_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to enable automatic watchdog feeding upon interrupts."]
    #[inline(always)]
    pub fn swd_auto_feed_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 18:27 - Adjusts the signal width sent to the super watchdog."]
    #[inline(always)]
    pub fn swd_signal_width(&mut self) -> crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16>>::new(self, 18)
    }
    #[doc = "Bit 28 - Set to reset the super watchdog reset flag."]
    #[inline(always)]
    pub fn swd_rst_flag_clr(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set to feed the super watchdog via SW."]
    #[inline(always)]
    pub fn swd_feed(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to disable super watchdog."]
    #[inline(always)]
    pub fn swd_disable(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to enable automatic watchdog feeding upon interrupts."]
    #[inline(always)]
    pub fn swd_auto_feed_en(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SWD_CONF` register"]
pub struct SWD_CONF_SPEC;
unsafe impl crate::RegisterSpec for SWD_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04b0_0000;
}
