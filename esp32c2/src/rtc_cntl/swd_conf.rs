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
    #[doc = "Bit 0 - swd reset flag"]
    #[inline(always)]
    pub fn swd_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - swd interrupt for feeding"]
    #[inline(always)]
    pub fn swd_feed_int(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 17 - Need add desc"]
    #[inline(always)]
    pub fn swd_bypass_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:27 - adjust signal width send to swd"]
    #[inline(always)]
    pub fn swd_signal_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x03ff) as u16)
    }
    #[doc = "Bit 28 - reset swd reset flag"]
    #[inline(always)]
    pub fn swd_rst_flag_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Sw feed swd"]
    #[inline(always)]
    pub fn swd_feed(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - disabel SWD"]
    #[inline(always)]
    pub fn swd_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - automatically feed swd when int comes"]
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
    #[doc = "Bit 0 - swd reset flag"]
    #[inline(always)]
    pub fn swd_reset_flag(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - swd interrupt for feeding"]
    #[inline(always)]
    pub fn swd_feed_int(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 17 - Need add desc"]
    #[inline(always)]
    pub fn swd_bypass_rst(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:27 - adjust signal width send to swd"]
    #[inline(always)]
    pub fn swd_signal_width(&mut self) -> crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SWD_CONF_SPEC, 10, u16>>::new(self, 18)
    }
    #[doc = "Bit 28 - reset swd reset flag"]
    #[inline(always)]
    pub fn swd_rst_flag_clr(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Sw feed swd"]
    #[inline(always)]
    pub fn swd_feed(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - disabel SWD"]
    #[inline(always)]
    pub fn swd_disable(&mut self) -> crate::BitWriter<'_, SWD_CONF_SPEC> {
        <crate::BitWriter<'_, SWD_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - automatically feed swd when int comes"]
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
