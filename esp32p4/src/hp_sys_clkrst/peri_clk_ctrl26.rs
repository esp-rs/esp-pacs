#[doc = "Register `PERI_CLK_CTRL26` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL26` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0xff) as u8)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 10)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 20)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL26` register"]
pub struct PERI_CLK_CTRL26_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL26_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
