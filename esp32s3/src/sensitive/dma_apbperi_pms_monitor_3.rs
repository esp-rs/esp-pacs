#[doc = "Register `DMA_APBPERI_PMS_MONITOR_3` reader"]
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
    #[doc = "Bit 0 - recorded dma's write status when dma access violated permission, 1(write), 0(read)"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - recorded dma's byte enable status when dma access violated permission"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_byteen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
}
#[doc = "`DMA_APBPERI_PMS_MONITOR_3` register"]
pub struct DMA_APBPERI_PMS_MONITOR_3_SPEC;
unsafe impl crate::RegisterSpec for DMA_APBPERI_PMS_MONITOR_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
