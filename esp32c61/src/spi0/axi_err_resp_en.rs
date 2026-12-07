#[doc = "Register `AXI_ERR_RESP_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AXI_ERR_RESP_EN` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable AXI response function for mmu valid err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable AXI response function for mmu gid err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_gid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to enable AXI response function for axi size err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_size(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to enable AXI response function for axi flash err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_flash(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable AXI response function for mmu ecc err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_ecc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to enable AXI response function for mmu sens in err axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_sens(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable AXI response function for axi wstrb err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_wstrb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to enable AXI response function for mmu valid err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to enable AXI response function for mmu gid err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_gid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to enable AXI response function for mmu ecc err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_ecc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to enable AXI response function for mmu sensitive err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_sens(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to enable AXI response function for axi size err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_axi_size(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to enable AXI response function for mmu valid err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_vld(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enable AXI response function for mmu gid err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_gid(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to enable AXI response function for axi size err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_size(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to enable AXI response function for axi flash err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_flash(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable AXI response function for mmu ecc err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_ecc(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to enable AXI response function for mmu sens in err axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_mmu_sens(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable AXI response function for axi wstrb err in axi write trans."]
    #[inline(always)]
    pub fn aw_resp_en_axi_wstrb(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to enable AXI response function for mmu valid err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_vld(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to enable AXI response function for mmu gid err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_gid(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to enable AXI response function for mmu ecc err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_ecc(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to enable AXI response function for mmu sensitive err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_mmu_sens(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to enable AXI response function for axi size err in axi read trans."]
    #[inline(always)]
    pub fn ar_resp_en_axi_size(&mut self) -> crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC> {
        <crate::BitWriter<'_, AXI_ERR_RESP_EN_SPEC>>::new(self, 11)
    }
}
#[doc = "`AXI_ERR_RESP_EN` register"]
pub struct AXI_ERR_RESP_EN_SPEC;
unsafe impl crate::RegisterSpec for AXI_ERR_RESP_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
