#[doc = "Register `SMEM_DDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_DDR` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn var_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rdat_swp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wdat_swp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cmd_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:11"]
    #[inline(always)]
    pub fn outminbytelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x7f) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tx_ddr_msk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rx_ddr_msk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:20"]
    #[inline(always)]
    pub fn usr_ddr_dqs_thd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x7f) as u8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn dqs_loop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_diff_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dqs_ca_in(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn hyperbus_dummy_2x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_diff_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn octa_ram_addr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn hyperbus_ca(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn var_dummy(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rdat_swp(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wdat_swp(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cmd_dis(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:11"]
    #[inline(always)]
    pub fn outminbytelen(&mut self) -> crate::FieldWriter<'_, SMEM_DDR_SPEC, 7> {
        <crate::FieldWriter<'_, SMEM_DDR_SPEC, 7>>::new(self, 5)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tx_ddr_msk_en(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rx_ddr_msk_en(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:20"]
    #[inline(always)]
    pub fn usr_ddr_dqs_thd(&mut self) -> crate::FieldWriter<'_, SMEM_DDR_SPEC, 7> {
        <crate::FieldWriter<'_, SMEM_DDR_SPEC, 7>>::new(self, 14)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn dqs_loop(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_diff_en(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dqs_ca_in(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn hyperbus_dummy_2x(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_diff_inv(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn octa_ram_addr(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn hyperbus_ca(&mut self) -> crate::BitWriter<'_, SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SMEM_DDR_SPEC>>::new(self, 30)
    }
}
#[doc = "`SMEM_DDR` register"]
pub struct SMEM_DDR_SPEC;
unsafe impl crate::RegisterSpec for SMEM_DDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3020;
}
