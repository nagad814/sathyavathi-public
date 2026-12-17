import { useMutation, useQueryClient } from '@tanstack/react-query'
import { MEMORIES_KEY } from '@/entities/memory/memory-queries'
import {
  api,
  dataOrThrow,
  okOrThrow,
  type CreateMemory,
  type SupersedeMemory,
  type UpdateMemory,
} from '@/shared/api/client'
import { toast } from '@/shared/lib/toast'

/** D64/D69 memory writes: run, refresh every memory list and context, toast failures. */
const useMemoryWrite = <Args, Data>(
  write: (args: Args) => Promise<Data>,
  onDone?: () => void
) => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: write,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: MEMORIES_KEY })
      onDone?.()
    },
    onError: (error) => toast.error(error.message),
  })
}

export const useCreateMemory = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async (input: CreateMemory) =>
      dataOrThrow(
        await api.POST('/api/projects/{key}/memories', {
          params: { path: { key: projectKey } },
          body: input,
        })
      ),
    onDone
  )

export const useUpdateMemory = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async ({ id, change }: { id: number; change: UpdateMemory }) =>
      dataOrThrow(
        await api.PATCH('/api/projects/{key}/memories/{id}', {
          params: { path: { key: projectKey, id } },
          body: change,
        })
      ),
    onDone
  )

export const useSupersedeMemory = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async ({ id, input }: { id: number; input: SupersedeMemory }) =>
      dataOrThrow(
        await api.POST('/api/projects/{key}/memories/{id}/supersede', {
          params: { path: { key: projectKey, id } },
          body: input,
        })
      ),
    onDone
  )

export const useRetireMemory = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async (id: number) =>
      okOrThrow(
        await api.POST('/api/projects/{key}/memories/{id}/retire', {
          params: { path: { key: projectKey, id } },
        })
      ),
    onDone
  )

export const useForgetMemory = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async (id: number) =>
      okOrThrow(
        await api.DELETE('/api/projects/{key}/memories/{id}', {
          params: { path: { key: projectKey, id } },
        })
      ),
    onDone
  )

export const useDreamMemories = (projectKey: string, onDone?: () => void) =>
  useMemoryWrite(
    async (message: (embedded: number, retired: number) => string) => {
      const report = dataOrThrow(
        await api.POST('/api/projects/{key}/memories/dream', {
          params: { path: { key: projectKey } },
        })
      )
      toast.success(message(report.embedded, report.retired_duplicates))
      return report
    },
    onDone
  )
