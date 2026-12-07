#[doc = "Register `DMAMISSEDFR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMAMISSEDFR` writer"]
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
    #[doc = "Bits 0:15 - Missed Frame Counter This field indicates the number of frames missed by the controller because of the Host Receive Buffer being unavailable This counter is incremented each time the DMA discards an incoming frame The counter is cleared when this register is read with mci_be_i\\[0\\] at 1’b1"]
    #[inline(always)]
    pub fn misfrmcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Overflow Bit for Missed Frame Counter This bit is set every time Missed Frame Counter _Bits\\[15:0\\]_ overflows, that is, the DMA discards an incoming frame because of the Host Receive Buffer being unavailable with the missed frame counter at maximum value In such a scenario, the Missed frame counter is reset to allzeros and this bit indicates that the rollover happened"]
    #[inline(always)]
    pub fn miscntovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:27 - Overflow Frame Counter This field indicates the number of frames missed by the application This counter is incremented each time the MTL FIFO overflows The counter is cleared when this register is read with mci_be_i\\[2\\] at 1’b1"]
    #[inline(always)]
    pub fn ovffrmcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x07ff) as u16)
    }
    #[doc = "Bit 28 - Overflow Bit for FIFO Overflow Counter This bit is set every time the Overflow Frame Counter _Bits\\[27:17\\]_ overflows, that is, the Rx FIFO overflows with the overflow frame counter at maximum value In such a scenario, the overflow frame counter is reset to allzeros and this bit indicates that the rollover happened"]
    #[inline(always)]
    pub fn ovfcntovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Missed Frame Counter This field indicates the number of frames missed by the controller because of the Host Receive Buffer being unavailable This counter is incremented each time the DMA discards an incoming frame The counter is cleared when this register is read with mci_be_i\\[0\\] at 1’b1"]
    #[inline(always)]
    pub fn misfrmcnt(&mut self) -> crate::FieldWriter<'_, DMAMISSEDFR_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DMAMISSEDFR_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - Overflow Bit for Missed Frame Counter This bit is set every time Missed Frame Counter _Bits\\[15:0\\]_ overflows, that is, the DMA discards an incoming frame because of the Host Receive Buffer being unavailable with the missed frame counter at maximum value In such a scenario, the Missed frame counter is reset to allzeros and this bit indicates that the rollover happened"]
    #[inline(always)]
    pub fn miscntovf(&mut self) -> crate::BitWriter<'_, DMAMISSEDFR_SPEC> {
        <crate::BitWriter<'_, DMAMISSEDFR_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:27 - Overflow Frame Counter This field indicates the number of frames missed by the application This counter is incremented each time the MTL FIFO overflows The counter is cleared when this register is read with mci_be_i\\[2\\] at 1’b1"]
    #[inline(always)]
    pub fn ovffrmcnt(&mut self) -> crate::FieldWriter<'_, DMAMISSEDFR_SPEC, 11, u16> {
        <crate::FieldWriter<'_, DMAMISSEDFR_SPEC, 11, u16>>::new(self, 17)
    }
    #[doc = "Bit 28 - Overflow Bit for FIFO Overflow Counter This bit is set every time the Overflow Frame Counter _Bits\\[27:17\\]_ overflows, that is, the Rx FIFO overflows with the overflow frame counter at maximum value In such a scenario, the overflow frame counter is reset to allzeros and this bit indicates that the rollover happened"]
    #[inline(always)]
    pub fn ovfcntovf(&mut self) -> crate::BitWriter<'_, DMAMISSEDFR_SPEC> {
        <crate::BitWriter<'_, DMAMISSEDFR_SPEC>>::new(self, 28)
    }
}
#[doc = "`DMAMISSEDFR` register"]
pub struct DMAMISSEDFR_SPEC;
unsafe impl crate::RegisterSpec for DMAMISSEDFR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
