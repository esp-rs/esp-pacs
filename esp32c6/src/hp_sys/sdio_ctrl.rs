#[doc = "Register `SDIO_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDIO_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit as 1 to disable SDIO_PROB function. disable by default."]
    #[inline(always)]
    pub fn dis_sdio_prob(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable sdio slave to access other peripherals on the chip"]
    #[inline(always)]
    pub fn sdio_win_access_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit as 1 to disable SDIO_PROB function. disable by default."]
    #[inline(always)]
    pub fn dis_sdio_prob(&mut self) -> crate::BitWriter<'_, SDIO_CTRL_SPEC> {
        <crate::BitWriter<'_, SDIO_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Enable sdio slave to access other peripherals on the chip"]
    #[inline(always)]
    pub fn sdio_win_access_en(&mut self) -> crate::BitWriter<'_, SDIO_CTRL_SPEC> {
        <crate::BitWriter<'_, SDIO_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`SDIO_CTRL` register"]
pub struct SDIO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SDIO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
