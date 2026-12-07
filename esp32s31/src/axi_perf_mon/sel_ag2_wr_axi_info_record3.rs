#[doc = "Register `SEL_AG2_WR_AXI_INFO_RECORD3` reader"]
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
    #[doc = "Bits 0:15 - The latest x axi transaction information record for sel agent, \\[7:0\\] for AWLEN, \\[23:8\\] for AWID"]
    #[inline(always)]
    pub fn sel_ag2_wr_axi_info_record3(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`SEL_AG2_WR_AXI_INFO_RECORD3` register"]
pub struct SEL_AG2_WR_AXI_INFO_RECORD3_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG2_WR_AXI_INFO_RECORD3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
