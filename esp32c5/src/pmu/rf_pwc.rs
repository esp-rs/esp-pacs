#[doc = "Register `RF_PWC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RF_PWC` writer"]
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
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn xpd_ckgen5g(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn xpd_tc5g_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn xpd_rx5g_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn perif_i2c_rstb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn xpd_perif_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn xpd_txrf_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xpd_rfrx_pbus(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn xpd_ckgen_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn xpd_pll_i2c(&self) -> crate::BitReader {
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
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn xpd_ckgen5g(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn xpd_tc5g_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn xpd_rx5g_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn perif_i2c_rstb(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn xpd_perif_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn xpd_txrf_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xpd_rfrx_pbus(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn xpd_ckgen_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn xpd_pll_i2c(&mut self) -> crate::BitWriter<'_, RF_PWC_SPEC> {
        <crate::BitWriter<'_, RF_PWC_SPEC>>::new(self, 31)
    }
}
#[doc = "`RF_PWC` register"]
pub struct RF_PWC_SPEC;
unsafe impl crate::RegisterSpec for RF_PWC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800_0000;
}
