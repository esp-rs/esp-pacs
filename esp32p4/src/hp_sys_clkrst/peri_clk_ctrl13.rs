#[doc = "Register `PERI_CLK_CTRL13` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL13` writer"]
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
    pub fn i2s0_rx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:20 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
    #[doc = "Bits 21:29 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 21) & 0x01ff) as u16)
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
    pub fn i2s0_rx_div_z(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_yn1(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL13_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL13_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL13_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL13_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:20 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_n(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 8>>::new(self, 13)
    }
    #[doc = "Bits 21:29 - Reserved"]
    #[inline(always)]
    pub fn i2s0_tx_div_x(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL13_SPEC, 9, u16>>::new(self, 21)
    }
}
#[doc = "`PERI_CLK_CTRL13` register"]
pub struct PERI_CLK_CTRL13_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL13_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
