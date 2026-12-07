#[doc = "Register `DMA_APBPERI_PMS_MONITOR_2` reader"]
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
    #[doc = "Bit 0 - recorded dma's interrupt status when dma access violated permission"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_intr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - recorded dma's world status when dma access violated permission"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_world(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:24 - recorded dma's address bit\\[25:4\\] status when dma access violated permission, real address is 0x3c00_0000+addr*16"]
    #[inline(always)]
    pub fn dma_apbperi_pms_monitor_violate_status_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 3) & 0x003f_ffff)
    }
}
#[doc = "`DMA_APBPERI_PMS_MONITOR_2` register"]
pub struct DMA_APBPERI_PMS_MONITOR_2_SPEC;
unsafe impl crate::RegisterSpec for DMA_APBPERI_PMS_MONITOR_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
