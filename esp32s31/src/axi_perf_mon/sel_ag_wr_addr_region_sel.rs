#[doc = "Register `SEL_AG_WR_ADDR_REGION_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG_WR_ADDR_REGION_SEL` writer"]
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
    #[doc = "Bits 0:2 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag0_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag1_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag2_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag3_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag4_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag5_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag6_wr_addr_region_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag0_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag1_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag2_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag3_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:14 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag4_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag5_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20 - SW config Write region select, use with mask and filter, only when addr in one region and this region has been sel, will measure the transaction data num"]
    #[inline(always)]
    pub fn sel_ag6_wr_addr_region_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, SEL_AG_WR_ADDR_REGION_SEL_SPEC, 3>>::new(self, 18)
    }
}
#[doc = "`SEL_AG_WR_ADDR_REGION_SEL` register"]
pub struct SEL_AG_WR_ADDR_REGION_SEL_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG_WR_ADDR_REGION_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
