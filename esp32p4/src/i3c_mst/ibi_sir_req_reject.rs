#[doc = "Register `IBI_SIR_REQ_REJECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IBI_SIR_REQ_REJECT` writer"]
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
    #[doc = "Bits 0:31 - The application of controller can decide whether to send ACK or NACK for Slave request received from any I3C device. A device specific response control bit is provided to select the response option, Master will ACK/NACK the Master Request based on programming of control bit, corresponding to the interrupting device. 0:ACK the SIR Request 1:NACK and send direct auto disable CCC"]
    #[inline(always)]
    pub fn reg_sir_req_reject(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The application of controller can decide whether to send ACK or NACK for Slave request received from any I3C device. A device specific response control bit is provided to select the response option, Master will ACK/NACK the Master Request based on programming of control bit, corresponding to the interrupting device. 0:ACK the SIR Request 1:NACK and send direct auto disable CCC"]
    #[inline(always)]
    pub fn reg_sir_req_reject(
        &mut self,
    ) -> crate::FieldWriter<'_, IBI_SIR_REQ_REJECT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, IBI_SIR_REQ_REJECT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`IBI_SIR_REQ_REJECT` register"]
pub struct IBI_SIR_REQ_REJECT_SPEC;
unsafe impl crate::RegisterSpec for IBI_SIR_REQ_REJECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
