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
    #[doc = "Bit 0 - Represents the SWD whether has generated the reset signal.\\\\0 :No \\\\1: Yes"]
    #[inline(always)]
    pub fn swd_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 18 - Configure this bit to enable to feed SWD automatically by hardware. \\\\0: Disable \\\\1: Enable"]
    #[inline(always)]
    pub fn swd_auto_feed_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 20:29 - Configure the SWD signal length that output to analog circuit. \\\\ Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn swd_signal_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - Configure this bit to disable the SWD.\\\\ 0: Enable the SWD\\\\ 1: Disable the SWD"]
    #[inline(always)]
    pub fn swd_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 18 - Configure this bit to enable to feed SWD automatically by hardware. \\\\0: Disable \\\\1: Enable"]
    #[inline(always)]
    pub fn swd_auto_feed_en(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configure this bit to clear SWD reset flag.\\\\ 0:Invalid \\\\ 1: Clear the reset flag"]
    #[inline(always)]
    pub fn swd_rst_flag_clr(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:29 - Configure the SWD signal length that output to analog circuit. \\\\ Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn swd_signal_width(&mut self) -> crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16>>::new(self, 20)
    }
    #[doc = "Bit 30 - Configure this bit to disable the SWD.\\\\ 0: Enable the SWD\\\\ 1: Disable the SWD"]
    #[inline(always)]
    pub fn swd_disable(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configure this bit to feed the SWD.\\\\ 0: Invalid\\\\ 1: Feed SWD"]
    #[inline(always)]
    pub fn swd_feed(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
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
    const RESET_VALUE: u32 = 0x12c0_0000;
}
