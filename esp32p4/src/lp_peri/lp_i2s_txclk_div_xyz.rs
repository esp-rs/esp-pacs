#[doc = "Register `LP_I2S_TXCLK_DIV_XYZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_I2S_TXCLK_DIV_XYZ` writer"]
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
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x01ff) as u16)
    }
    #[doc = "Bits 14:22 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x01ff) as u16)
    }
    #[doc = "Bits 23:31 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 23) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_yn1(&mut self) -> crate::BitWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC> {
        <crate::BitWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_z(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16> {
        <crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16>>::new(self, 5)
    }
    #[doc = "Bits 14:22 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_y(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16> {
        <crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16>>::new(self, 14)
    }
    #[doc = "Bits 23:31 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clkm_div_x(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16> {
        <crate::FieldWriter<'_, LP_I2S_TXCLK_DIV_XYZ_SPEC, 9, u16>>::new(self, 23)
    }
}
#[doc = "`LP_I2S_TXCLK_DIV_XYZ` register"]
pub struct LP_I2S_TXCLK_DIV_XYZ_SPEC;
unsafe impl crate::RegisterSpec for LP_I2S_TXCLK_DIV_XYZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000;
}
