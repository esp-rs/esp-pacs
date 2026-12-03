#[doc = "Register `PERI_CLK_CTRL14` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL14` writer"]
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
    pub fn i2s0_tx_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn i2s0_mst_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:30 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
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
    pub fn i2s0_tx_div_y(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_z(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 9, u16>>::new(self, 9)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_yn1(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn i2s0_mst_clk_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL14_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:22 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 2>>::new(self, 21)
    }
    #[doc = "Bits 23:30 - Reserved"]
    #[inline(always)]
    pub fn i2s1_rx_div_n(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL14_SPEC, 8>>::new(self, 23)
    }
}
#[doc = "`PERI_CLK_CTRL14` register"]
pub struct PERI_CLK_CTRL14_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL14_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
