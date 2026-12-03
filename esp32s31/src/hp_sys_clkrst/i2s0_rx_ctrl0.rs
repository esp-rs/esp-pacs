#[doc = "Register `I2S0_RX_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2S0_RX_CTRL0` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn rx_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn rx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mst_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rx_clk_en(&mut self) -> crate::BitWriter<'_, I2S0_RX_CTRL0_SPEC> {
        <crate::BitWriter<'_, I2S0_RX_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn rx_clk_src_sel(&mut self) -> crate::FieldWriter<'_, I2S0_RX_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, I2S0_RX_CTRL0_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn rx_div_n(&mut self) -> crate::FieldWriter<'_, I2S0_RX_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, I2S0_RX_CTRL0_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mst_clk_sel(&mut self) -> crate::BitWriter<'_, I2S0_RX_CTRL0_SPEC> {
        <crate::BitWriter<'_, I2S0_RX_CTRL0_SPEC>>::new(self, 11)
    }
}
#[doc = "`I2S0_RX_CTRL0` register"]
pub struct I2S0_RX_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for I2S0_RX_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
