import * as z from 'zod'

export const remoteAccessStatusSchema = z.object({
  enabled: z.boolean(),
})

export type RemoteAccessStatus = z.infer<typeof remoteAccessStatusSchema>

export const localNetworkInfoSchema = z.object({
  address: z.string().nullable(),
  port: z.number(),
})

export type LocalNetworkInfo = z.infer<typeof localNetworkInfoSchema>
