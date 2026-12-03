#[doc = "Register `SEL_AG3_RD_AXI_INFO_RECORD1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - The latest x axi transaction information record for sel agent, \\[7:0\\] for ARLEN, \\[23:8\\] for ARID"]
    #[inline(always)]
    pub fn sel_ag3_rd_axi_info_record1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`SEL_AG3_RD_AXI_INFO_RECORD1` register"]
pub struct SEL_AG3_RD_AXI_INFO_RECORD1_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG3_RD_AXI_INFO_RECORD1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
