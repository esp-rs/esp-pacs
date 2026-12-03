#[doc = "Register `SDIO_HOST_FUNC_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDIO_HOST_FUNC_CTRL0` writer"]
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
    #[doc = "Bits 1:4 - need_des"]
    #[inline(always)]
    pub fn clk_edge_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:8 - need_des"]
    #[inline(always)]
    pub fn clk_edge_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn clk_edge_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:15 - need_des"]
    #[inline(always)]
    pub fn slf_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn drv_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - need_des"]
    #[inline(always)]
    pub fn sam_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn slf_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn drv_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn sam_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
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
    pub fn clk_edge_cfg_update(&mut self) -> crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - need_des"]
    #[inline(always)]
    pub fn clk_edge_l(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bits 5:8 - need_des"]
    #[inline(always)]
    pub fn clk_edge_h(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4>>::new(self, 5)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn clk_edge_n(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:15 - need_des"]
    #[inline(always)]
    pub fn slf_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3>>::new(self, 13)
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn drv_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 19:21 - need_des"]
    #[inline(always)]
    pub fn sam_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC, 3>>::new(self, 19)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn slf_clk_en(&mut self) -> crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn drv_clk_en(&mut self) -> crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn sam_clk_en(&mut self) -> crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SDIO_HOST_FUNC_CTRL0_SPEC>>::new(self, 24)
    }
}
#[doc = "`SDIO_HOST_FUNC_CTRL0` register"]
pub struct SDIO_HOST_FUNC_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for SDIO_HOST_FUNC_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
