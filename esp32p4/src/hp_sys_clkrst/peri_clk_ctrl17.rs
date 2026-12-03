#[doc = "Register `PERI_CLK_CTRL17` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL17` writer"]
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
    pub fn i2s1_tx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn i2s1_tx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn i2s1_mst_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:30 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x01ff) as u16)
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
    pub fn i2s1_tx_div_z(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn i2s1_tx_div_yn1(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn i2s1_mst_clk_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL17_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_div_n(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:30 - Reserved"]
    #[inline(always)]
    pub fn i2s2_rx_div_x(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL17_SPEC, 9, u16>>::new(self, 22)
    }
}
#[doc = "`PERI_CLK_CTRL17` register"]
pub struct PERI_CLK_CTRL17_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL17_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
