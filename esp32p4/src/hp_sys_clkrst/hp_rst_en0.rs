#[doc = "Register `HP_RST_EN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_RST_EN0` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn rst_en_corectrl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_top(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn rst_en_regdma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn rst_en_core0_global(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn rst_en_core1_global(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn rst_en_coretrace0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn rst_en_coretrace1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hp_tcm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hp_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_i0_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_i1_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_d_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2_mem(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2memmon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn rst_en_tcmmon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn rst_en_gdma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn rst_en_mspi_axi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dual_mspi_axi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn rst_en_mspi_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dual_mspi_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dsi_brg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn rst_en_csi_host(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn rst_en_csi_brg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn rst_en_isp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn rst_en_jpeg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dma2d(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn rst_en_corectrl(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_top(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group1(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group2(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group3(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_peri_group4(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn rst_en_regdma(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn rst_en_core0_global(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn rst_en_core1_global(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn rst_en_coretrace0(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn rst_en_coretrace1(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hp_tcm(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hp_cache(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_i0_cache(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_i1_cache(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l1_d_cache(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2_cache(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2_mem(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn rst_en_l2memmon(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn rst_en_tcmmon(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn rst_en_pvt_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn rst_en_gdma(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn rst_en_mspi_axi(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dual_mspi_axi(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn rst_en_mspi_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dual_mspi_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dsi_brg(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn rst_en_csi_host(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn rst_en_csi_brg(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn rst_en_isp(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn rst_en_jpeg(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn rst_en_dma2d(&mut self) -> crate::BitWriter<'_, HP_RST_EN0_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN0_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_RST_EN0` register"]
pub struct HP_RST_EN0_SPEC;
unsafe impl crate::RegisterSpec for HP_RST_EN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
