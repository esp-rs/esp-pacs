#[doc = "Register `PERI_CLK_CTRL19` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL19` writer"]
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
    #[doc = "Bits 0:8 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
    #[doc = "Bits 18:26 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x01ff) as u16)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn i2s2_mst_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:8 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_x(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_y(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 9)
    }
    #[doc = "Bits 18:26 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_z(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 18)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_yn1(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn i2s2_mst_clk_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC>>::new(self, 31)
    }
}
#[doc = "`PERI_CLK_CTRL19` register"]
pub struct PERI_CLK_CTRL19_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL19_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
