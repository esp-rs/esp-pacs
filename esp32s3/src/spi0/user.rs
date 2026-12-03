#[doc = "Register `USER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USER` writer"]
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
    #[doc = "Bit 6 - Set this bit to keep SPI_CS low when MSPI is in DONE state."]
    #[inline(always)]
    pub fn cs_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to keep SPI_CS low when MSPI is in PREP state."]
    #[inline(always)]
    pub fn cs_setup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 9 - This bit, combined with SPI_MEM_CK_IDLE_EDGE bit, is used to change the clock mode 0~3 of SPI_CLK."]
    #[inline(always)]
    pub fn ck_out_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 26 - SPI_CLK is disabled(No clock edges) in DUMMY phase when the bit is enable."]
    #[inline(always)]
    pub fn usr_dummy_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 29 - This bit enable the DUMMY phase of an SPI transfer."]
    #[inline(always)]
    pub fn usr_dummy(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - Set this bit to keep SPI_CS low when MSPI is in DONE state."]
    #[inline(always)]
    pub fn cs_hold(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to keep SPI_CS low when MSPI is in PREP state."]
    #[inline(always)]
    pub fn cs_setup(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 9 - This bit, combined with SPI_MEM_CK_IDLE_EDGE bit, is used to change the clock mode 0~3 of SPI_CLK."]
    #[inline(always)]
    pub fn ck_out_edge(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 26 - SPI_CLK is disabled(No clock edges) in DUMMY phase when the bit is enable."]
    #[inline(always)]
    pub fn usr_dummy_idle(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 29 - This bit enable the DUMMY phase of an SPI transfer."]
    #[inline(always)]
    pub fn usr_dummy(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 29)
    }
}
#[doc = "`USER` register"]
pub struct USER_SPEC;
unsafe impl crate::RegisterSpec for USER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
